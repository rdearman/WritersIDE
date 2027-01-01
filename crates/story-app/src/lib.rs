use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::time::{SystemTime, UNIX_EPOCH};
use std::{
    fs,
    path::{Path, PathBuf},
};
use story_core::*;
use story_storage::{
    ApprovedKnowledgeClaim, ConflictResolution, DiagnosticSuppressionRecord,
    ExternalManuscriptTextVersion, ProjectStore, Result as StorageResult, SceneRecord,
    StorageError,
};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error(transparent)]
    Storage(#[from] StorageError),
    #[error("invalid domain input: {0}")]
    Domain(String),
    #[error(transparent)]
    Pipeline(#[from] story_pipeline::PipelineError),
    #[error(transparent)]
    Git(#[from] story_git::GitError),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error("user preferences error: {0}")]
    Preferences(String),
}
pub type Result<T> = std::result::Result<T, AppError>;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProjectSymbolDefinition {
    pub entity_kind: String,
    pub entity_id: String,
    pub name: String,
    pub aliases: Vec<String>,
    pub source_path: Option<PathBuf>,
}

#[derive(Clone)]
struct SceneMergeCheckpoint {
    primary: SceneId,
    metadata: Scene,
    original_text: String,
    merged_text: String,
    characters: Vec<(CharacterId, ParticipationRole)>,
    plots: Vec<ScenePlotline>,
    events: Vec<(EventId, String)>,
    custom: Vec<(CustomFieldDefinition, Option<FieldValue>)>,
}

#[derive(Clone)]
struct SceneMergeUndoState {
    checkpoint: SceneMergeCheckpoint,
    scene_ids: Vec<SceneId>,
    archived_sources: Vec<SceneId>,
    source_states: Vec<SceneMergeSceneState>,
    merged_metadata: Scene,
    merged_characters: Vec<(CharacterId, ParticipationRole)>,
    merged_plots: Vec<ScenePlotline>,
    merged_events: Vec<(EventId, String)>,
    merged_custom: Vec<(CustomFieldDefinition, Option<FieldValue>)>,
    included: bool,
    applied: bool,
}

#[derive(Clone)]
struct PluginCharacterCreationUndo {
    characters: Vec<PluginCharacterCreationEntry>,
    applied: bool,
}

#[derive(Clone)]
struct PluginCharacterCreationEntry {
    character: Character,
    custom_metadata: Vec<(CustomFieldDefinition, Option<FieldValue>)>,
}

#[derive(Clone)]
struct PluginCharacterAssociationUndo {
    scene: SceneId,
    characters: Vec<CharacterId>,
    before: Vec<(CharacterId, ParticipationRole)>,
    after: Vec<(CharacterId, ParticipationRole)>,
    applied: bool,
}

#[derive(Clone)]
struct PluginCharacterRelationshipUndo {
    changes: Vec<(Option<CharacterRelationship>, Option<CharacterRelationship>)>,
    applied: bool,
}

#[derive(Clone)]
struct PluginCharacterUpdateUndo {
    before: Character,
    after: Character,
    fields: BTreeSet<String>,
    applied: bool,
}

#[derive(Clone)]
struct PluginCustomMetadataUndo {
    owner: CustomFieldOwner,
    field: FieldId,
    before: Option<FieldValue>,
    after: Option<FieldValue>,
    applied: bool,
}

fn plugin_character_field(character: &Character, field: &str) -> Option<serde_json::Value> {
    let value = match field {
        "preferred_name" => serde_json::Value::String(character.preferred_name.clone()),
        "aliases" => serde_json::to_value(&character.aliases).ok()?,
        "description" => serde_json::Value::String(character.description.clone()),
        "background" => serde_json::Value::String(character.background.clone()),
        "goals" => serde_json::Value::String(character.goals.clone()),
        "motivations" => serde_json::Value::String(character.motivations.clone()),
        "secrets" => serde_json::Value::String(character.secrets.clone()),
        "internal_conflict" => serde_json::Value::String(character.internal_conflict.clone()),
        "external_conflict" => serde_json::Value::String(character.external_conflict.clone()),
        "status" => serde_json::Value::String(character.status.clone()),
        "role" => serde_json::Value::String(character.role.clone()),
        "public_mask" => serde_json::Value::String(character.public_mask.clone()),
        "vulnerability" => serde_json::Value::String(character.vulnerability.clone()),
        "moral_boundary" => serde_json::Value::String(character.moral_boundary.clone()),
        "notes" => serde_json::Value::String(character.notes.clone()),
        "primary_plotline_id" => character
            .primary_plotline_id
            .map(|id| serde_json::Value::String(id.to_string()))
            .unwrap_or(serde_json::Value::Null),
        _ => return None,
    };
    Some(value)
}

fn copy_plugin_character_fields(
    target: &mut Character,
    source: &Character,
    fields: &BTreeSet<String>,
) {
    for field in fields {
        match field.as_str() {
            "preferred_name" => target.preferred_name.clone_from(&source.preferred_name),
            "aliases" => target.aliases.clone_from(&source.aliases),
            "description" => target.description.clone_from(&source.description),
            "background" => target.background.clone_from(&source.background),
            "goals" => target.goals.clone_from(&source.goals),
            "motivations" => target.motivations.clone_from(&source.motivations),
            "secrets" => target.secrets.clone_from(&source.secrets),
            "internal_conflict" => target
                .internal_conflict
                .clone_from(&source.internal_conflict),
            "external_conflict" => target
                .external_conflict
                .clone_from(&source.external_conflict),
            "status" => target.status.clone_from(&source.status),
            "role" => target.role.clone_from(&source.role),
            "public_mask" => target.public_mask.clone_from(&source.public_mask),
            "vulnerability" => target.vulnerability.clone_from(&source.vulnerability),
            "moral_boundary" => target.moral_boundary.clone_from(&source.moral_boundary),
            "notes" => target.notes.clone_from(&source.notes),
            "primary_plotline_id" => target.primary_plotline_id = source.primary_plotline_id,
            _ => unreachable!("plugin Character fields are validated before use"),
        }
    }
}

fn plugin_character_fields_match(
    left: &Character,
    right: &Character,
    fields: &BTreeSet<String>,
) -> bool {
    fields
        .iter()
        .all(|field| plugin_character_field(left, field) == plugin_character_field(right, field))
}

#[derive(Clone)]
struct SceneMergeSceneState {
    metadata: Scene,
    text: String,
    chapter_id: Option<NodeId>,
    parent_scene_id: Option<SceneId>,
    position: Option<u32>,
    characters: Vec<(CharacterId, ParticipationRole)>,
    plots: Vec<ScenePlotline>,
    events: Vec<(EventId, String)>,
    custom: Vec<(CustomFieldDefinition, Option<FieldValue>)>,
    included: bool,
}

fn scene_merge_metadata_matches(left: &Scene, right: &Scene) -> bool {
    left.id == right.id
        && left.title == right.title
        && left.synopsis == right.synopsis
        && left.status == right.status
        && left.target_words == right.target_words
        && left.purpose == right.purpose
        && left.goal == right.goal
        && left.outcome == right.outcome
        && left.start_time == right.start_time
        && left.end_time == right.end_time
        && left.pov_character == right.pov_character
        && left.start_location == right.start_location
        && left.end_location == right.end_location
        && left.language_code == right.language_code
        && left.word_count_policy == right.word_count_policy
        && left.archived == right.archived
}

fn scene_plotlines_match(left: &[ScenePlotline], right: &[ScenePlotline]) -> bool {
    left.len() == right.len()
        && left.iter().all(|plot| {
            right.iter().any(|candidate| {
                candidate.plotline_id == plot.plotline_id
                    && candidate.role == plot.role
                    && candidate.share_basis_points == plot.share_basis_points
            })
        })
}

fn custom_field_values_match(
    left: &[(CustomFieldDefinition, Option<FieldValue>)],
    right: &[(CustomFieldDefinition, Option<FieldValue>)],
) -> bool {
    left.len() == right.len()
        && left.iter().all(|(definition, value)| {
            right
                .iter()
                .any(|(candidate, other_value)| candidate == definition && other_value == value)
        })
}

fn ranperen_field<'a>(item: &'a story_import::InventoryItem, names: &[&str]) -> Option<&'a str> {
    item.fields.iter().find_map(|(field, value)| {
        names
            .iter()
            .any(|name| field.trim().eq_ignore_ascii_case(name))
            .then_some(value.as_str())
            .filter(|value| !value.trim().is_empty())
    })
}

fn ranperen_list(value: &str) -> Vec<String> {
    value
        .split(['\n', '\r', ';'])
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(str::to_owned)
        .collect()
}

fn ranperen_entity_key(value: &str) -> String {
    value
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn ranperen_character_mentions(
    value: &str,
    known: &BTreeMap<String, CharacterId>,
) -> Vec<CharacterId> {
    let normalized = ranperen_entity_key(value);
    if let Some(id) = known.get(&normalized) {
        return vec![*id];
    }
    let mut names = known.keys().collect::<Vec<_>>();
    names.sort_by_key(|name| std::cmp::Reverse(name.len()));
    let mut found = Vec::new();
    for name in names {
        for (start, _) in normalized.match_indices(name) {
            let end = start + name.len();
            let before = normalized[..start].chars().next_back();
            let after = normalized[end..].chars().next();
            let separator = |character: char| {
                character.is_whitespace() || matches!(character, ',' | ';' | '/' | '&')
            };
            if before.is_none_or(separator) && after.is_none_or(separator) {
                let id = known[name];
                if !found.contains(&id) {
                    found.push(id);
                }
                break;
            }
        }
    }
    found
}

fn ranperen_time_of_day(value: &str) -> Option<i64> {
    let value = value.trim();
    if let Some(duration) = value.strip_prefix("PT") {
        let mut number = String::new();
        let mut seconds = 0_i64;
        for character in duration.chars() {
            if character.is_ascii_digit() || character == '.' {
                number.push(character);
                continue;
            }
            let amount = number.parse::<f64>().ok()?;
            number.clear();
            let scale = match character {
                'H' => 3_600.0,
                'M' => 60.0,
                'S' => 1.0,
                _ => return None,
            };
            seconds = seconds.checked_add((amount * scale).round() as i64)?;
        }
        return (0..86_400).contains(&seconds).then_some(seconds);
    }
    if let Ok(serial) = value.parse::<f64>()
        && (0.0..1.0).contains(&serial)
    {
        return Some((serial * 86_400.0).round() as i64);
    }
    let parts = value.split(':').collect::<Vec<_>>();
    if !(2..=3).contains(&parts.len()) {
        return None;
    }
    let hour = parts[0].parse::<i64>().ok()?;
    let minute = parts[1].parse::<i64>().ok()?;
    let second = parts
        .get(2)
        .and_then(|value| value.split('.').next())
        .unwrap_or("0")
        .parse::<i64>()
        .ok()?;
    if !(0..24).contains(&hour) || !(0..60).contains(&minute) || !(0..60).contains(&second) {
        return None;
    }
    Some(hour * 3_600 + minute * 60 + second)
}

fn ranperen_story_time(day: Option<&str>, clock: Option<&str>) -> Option<StoryTime> {
    let day = day?.trim().parse::<i64>().ok()?;
    if day < 0 {
        return None;
    }
    let lower = day.checked_mul(STORY_TICKS_PER_DAY)?;
    if let Some(clock) = clock
        && let Some(seconds) = ranperen_time_of_day(clock)
    {
        return lower.checked_add(seconds).map(StoryTime::exact);
    }
    let upper = lower.checked_add(STORY_TICKS_PER_DAY - 1)?;
    StoryTime::new(
        Some(lower + STORY_TICKS_PER_DAY / 2),
        Some(lower),
        Some(upper),
        TimePrecision::Bounded,
    )
    .ok()
}

/// Stable identity of one prose source participating in an authoring view.
/// The view is only a projection: persistence and undo remain owned by the
/// referenced scene or direct-prose document.
pub type ManuscriptDocumentIdentity = story_storage::ManuscriptTextDocumentId;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ManuscriptDocumentReference {
    pub identity: ManuscriptDocumentIdentity,
    pub title: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EmacsTagsExport {
    pub symbols_markdown: String,
    pub tags_file: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CompileBuildResult {
    pub configuration: String,
    pub format: String,
    pub status: String,
    pub outputs: Vec<String>,
    pub elapsed_millis: u128,
    pub warnings: Vec<String>,
    pub diagnostics: Vec<story_document::CompileDiagnostic>,
    pub log_path: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CompileRunRecord {
    pub version: u16,
    #[serde(default)]
    pub run_id: String,
    pub configuration: String,
    #[serde(default)]
    pub format: Option<String>,
    pub succeeded: bool,
    pub created_unix_millis: u128,
    pub elapsed_millis: u128,
    pub outputs: Vec<String>,
    pub warnings: Vec<String>,
    #[serde(default)]
    pub diagnostics: Vec<story_document::CompileDiagnostic>,
    pub error: Option<String>,
    #[serde(default)]
    pub source_fingerprint: Option<String>,
    #[serde(skip)]
    pub stale: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RanperenImportResult {
    pub run_id: ImportRunId,
    pub status: String,
    pub sections: usize,
    pub chapters: usize,
    pub scenes: Vec<SceneId>,
    pub characters: usize,
    pub plotlines: usize,
    pub locations: usize,
    pub source_rows: usize,
    pub warnings: Vec<String>,
    pub unsupported: Vec<String>,
}

/// Translation of one explicitly selected Scrivener compile format into WIDE's
/// renderer-neutral heading and separator controls. The import plan is
/// required because Scrivener section-type IDs have project-local meanings;
/// this function never infers a role from a binder title.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScrivenerCompilePresentation {
    pub presentation: story_document::CompilePresentation,
    pub warnings: Vec<String>,
}

/// Project-local bridge between a Scrivener compile format and a WIDE
/// assembly. The source format does not imply a WIDE output format; authors
/// choose EPUB, DOCX, PDF, or another renderer when compiling the profile.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ScrivenerEditionProfile {
    pub version: u16,
    pub source_format_id: String,
    #[serde(default)]
    pub display_name: String,
    pub assembly_id: String,
    pub presentation: story_document::CompilePresentation,
    #[serde(default)]
    pub warnings: Vec<String>,
}

type ScrivenerPublicationEntities =
    std::collections::BTreeMap<String, Vec<(Option<SceneId>, Option<ContentUnitId>)>>;

fn scrivener_scene_status(
    inventory: &story_import::ScrivenerProjectInventory,
    item: &story_import::ScrivenerBinderItem,
) -> SceneStatus {
    let source_status = item
        .fields
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case("Status"))
        .map(|(_, value)| {
            inventory
                .status_labels
                .get(value.trim())
                .map_or_else(|| value.trim().to_owned(), Clone::clone)
        });
    let explicit = source_status
        .as_deref()
        .filter(|value| !value.trim().is_empty() && !value.eq_ignore_ascii_case("No Status"))
        .map(|value| value.trim().to_ascii_lowercase().replace(['-', '_'], " "));
    match explicit.as_deref() {
        Some("idea") | Some("to do") => return SceneStatus::Idea,
        Some("outline") | Some("outlined") => return SceneStatus::Outlined,
        Some("ready to draft") | Some("ready") => return SceneStatus::ReadyToDraft,
        Some("drafting") | Some("in progress") | Some("draft") => {
            return SceneStatus::Drafting;
        }
        Some("first draft") | Some("draft complete") => return SceneStatus::DraftComplete,
        Some("revising") | Some("revised") | Some("revised draft") => {
            return SceneStatus::Revising;
        }
        Some("complete") | Some("finished") | Some("final") | Some("final draft") => {
            return SceneStatus::Complete;
        }
        Some("archived") => return SceneStatus::Archived,
        _ => {}
    }

    if item
        .content_markdown
        .as_deref()
        .is_some_and(|content| !content.trim().is_empty())
    {
        SceneStatus::Imported
    } else if item
        .synopsis
        .as_deref()
        .is_some_and(|synopsis| !synopsis.trim().is_empty())
    {
        SceneStatus::Outlined
    } else {
        SceneStatus::Idea
    }
}

fn scrivener_format_display_name(source_id: &str, index: usize) -> String {
    if uuid::Uuid::parse_str(source_id).is_ok() {
        return format!("Imported layout {}", index + 1);
    }
    let words = source_id
        .split(|character: char| !character.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(|word| {
            let mut chars = word.chars();
            chars
                .next()
                .map(|first| {
                    first.to_uppercase().collect::<String>() + &chars.as_str().to_lowercase()
                })
                .unwrap_or_default()
        })
        .collect::<Vec<_>>();
    if words.is_empty() {
        format!("Imported layout {}", index + 1)
    } else {
        words.join(" ")
    }
}

fn scrivener_profile_recipe(
    profile: &ScrivenerEditionProfile,
    format: story_document::CompileFormat,
    output: &str,
) -> Result<story_document::EditionRecipe> {
    if profile.version != 1 || uuid::Uuid::parse_str(&profile.assembly_id).is_err() {
        return Err(AppError::Domain("invalid Scrivener edition profile".into()));
    }
    let name = if profile.display_name.trim().is_empty() {
        scrivener_format_display_name(&profile.source_format_id, 0)
    } else {
        profile.display_name.clone()
    };
    let recipe = story_document::EditionRecipe {
        version: 1,
        name: format!("Scrivener · {name}"),
        format,
        assembly_id: Some(profile.assembly_id.clone()),
        output: output.to_owned(),
        metadata_title: None,
        metadata_author: None,
        cover_image: None,
        design: story_document::BookDesign::default(),
        expand_transclusions: false,
        spellcheck: false,
        language: None,
        dictionary: None,
        spelling_engine: story_document::SpellcheckEngine::default(),
        diagnostics: story_document::DiagnosticPolicy::default(),
        presentation: profile.presentation.clone(),
    };
    recipe.validate().map_err(AppError::Domain)?;
    Ok(recipe)
}

fn scrivener_profile_warning_diagnostics(
    profile: &ScrivenerEditionProfile,
) -> Vec<story_document::CompileDiagnostic> {
    profile
        .warnings
        .iter()
        .map(|warning| {
            let message = warning.replace(&profile.source_format_id, &profile.display_name);
            let message = message
                .split_whitespace()
                .map(|word| {
                    let identifier = word
                        .trim_matches(|character: char| {
                            !character.is_ascii_alphanumeric() && character != '-'
                        });
                    if uuid::Uuid::parse_str(identifier).is_ok() {
                        word.replace(identifier, "source identifier")
                    } else {
                        word.to_owned()
                    }
                })
                .collect::<Vec<_>>()
                .join(" ");
            story_document::CompileDiagnostic {
                code: "SCR001".into(),
                category: "imported-layout".into(),
                severity: story_document::DiagnosticSeverity::Warning,
                effective_level: None,
                message: format!("Imported layout '{}': {message}", profile.display_name),
                remediation_hint: Some(
                    "Review the source-format layout and publication selections in the import report before relying on this output.".into(),
                ),
                source_entity_id: None,
                source_range: None,
                generated_file: None,
                generated_line: None,
                suppressed_by: None,
                suppressed: false,
            }
        })
        .collect()
}

pub fn scrivener_compile_presentation(
    inventory: &story_import::ScrivenerProjectInventory,
    plan: &story_import::ScrivenerImportPlan,
    format_id: &str,
) -> Result<ScrivenerCompilePresentation> {
    use story_import::ScrivenerDestinationKind as Destination;

    let settings = inventory
        .compile_settings
        .as_ref()
        .ok_or_else(|| AppError::Domain("Scrivener compile settings are unavailable".into()))?;
    let format = settings
        .formats
        .iter()
        .find(|format| format.source_format_id == format_id)
        .ok_or_else(|| {
            AppError::Domain(format!(
                "Scrivener compile format '{format_id}' was not found"
            ))
        })?;
    let decisions = plan
        .decisions
        .iter()
        .map(|decision| (decision.source_document_id.as_str(), decision))
        .collect::<std::collections::BTreeMap<_, _>>();
    let mut presentation = story_document::CompilePresentation::default();
    let mut warnings = Vec::new();
    let mut title_policies =
        std::collections::BTreeMap::<Destination, std::collections::BTreeSet<bool>>::new();
    let mut chapter_title_templates = std::collections::BTreeSet::new();
    let mut untemplated_chapter_titles = false;
    let mut separators = std::collections::BTreeSet::new();

    for item in &inventory.items {
        let Some(decision) = decisions.get(item.source_document_id.as_str()) else {
            continue;
        };
        let destination = decision.destination_kind;
        let publication_kind = matches!(
            destination,
            Destination::Section
                | Destination::Chapter
                | Destination::Scene
                | Destination::FrontMatter
                | Destination::BackMatter
        );
        if !publication_kind {
            continue;
        }
        let selected_matter = match destination {
            Destination::FrontMatter => {
                decision.include_in_import
                    && format.add_default_front_matter == Some(true)
                    && format.default_front_matter_id.as_deref()
                        == Some(item.source_document_id.as_str())
            }
            Destination::BackMatter => {
                decision.include_in_import
                    && format.add_default_back_matter == Some(true)
                    && format.default_back_matter_id.as_deref()
                        == Some(item.source_document_id.as_str())
            }
            _ => decision.include_in_import && item.include_in_compile != Some(false),
        };
        if !selected_matter {
            continue;
        }
        let Some(section_type_id) = inventory.effective_section_type_id(item) else {
            continue;
        };
        let section_type_name = inventory
            .section_types
            .get(section_type_id)
            .map(String::as_str)
            .unwrap_or("unlabelled");
        let Some(layout_id) = format.section_layouts.get(section_type_id) else {
            warnings.push(format!(
                "'{}' (Scrivener section type '{section_type_name}') has no layout assignment in format '{format_id}'",
                item.title
            ));
            continue;
        };
        let layout = match scrivener_layout_by_reference(format, layout_id) {
            Ok(Some(layout)) => layout,
            Ok(None) => {
                warnings.push(format!(
                    "layout '{layout_id}' for '{}' (Scrivener section type '{section_type_name}') is not available in format '{format_id}'",
                    item.title
                ));
                continue;
            }
            Err(()) => {
                warnings.push(format!(
                    "layout reference '{layout_id}' for '{}' (Scrivener section type '{section_type_name}') is ambiguous in format '{format_id}'",
                    item.title
                ));
                continue;
            }
        };
        if matches!(
            destination,
            Destination::Section
                | Destination::Chapter
                | Destination::Scene
                | Destination::FrontMatter
                | Destination::BackMatter
        ) && let Some(include_titles) = layout.include_titles
        {
            let policy_destination = if matches!(
                destination,
                Destination::FrontMatter | Destination::BackMatter
            ) {
                Destination::FrontMatter
            } else {
                destination
            };
            title_policies
                .entry(policy_destination)
                .or_default()
                .insert(include_titles);
        }
        let numbered_chapter_template = (destination == Destination::Chapter
            && layout.include_titles != Some(false))
        .then(|| scrivener_chapter_title_template(layout))
        .flatten();
        if destination == Destination::Chapter && layout.include_titles != Some(false) {
            if let Some(template) = numbered_chapter_template.as_ref() {
                chapter_title_templates.insert(template.clone());
            } else {
                untemplated_chapter_titles = true;
            }
        }
        if (layout.title_prefix.is_some() || layout.title_suffix.is_some())
            && numbered_chapter_template.is_none()
        {
            warnings.push(format!("Scrivener layout '{layout_id}' has title prefix/suffix content that is not represented by WIDE's heading visibility controls"));
        }
        if layout.text_prefix.is_some() || layout.text_suffix.is_some() {
            warnings.push(format!("Scrivener layout '{layout_id}' has body prefix/suffix content that requires a richer Compile IR mapping"));
        }
        if matches!(destination, Destination::Scene)
            && let (Some(kind), Some(text)) = (
                &layout.between_separator_kind,
                &layout.between_separator_text,
            )
        {
            separators.insert((kind.clone(), text.clone()));
        }
    }

    for (destination, policies) in title_policies {
        if policies.len() > 1 {
            warnings.push(format!("Scrivener format '{format_id}' assigns conflicting heading visibility to {destination:?} documents; WIDE left that setting unchanged"));
            continue;
        }
        let include = *policies.iter().next().expect("non-empty policies");
        match destination {
            Destination::Section => presentation.include_section_titles = include,
            Destination::Chapter => presentation.include_chapter_titles = include,
            Destination::Scene => presentation.include_scene_titles = include,
            Destination::FrontMatter | Destination::BackMatter => {
                presentation.include_matter_titles = include;
            }
            _ => {}
        }
    }
    if chapter_title_templates.len() == 1 && !untemplated_chapter_titles {
        presentation.chapter_title_template = chapter_title_templates.into_iter().next();
    } else if !chapter_title_templates.is_empty() {
        warnings.push(format!("Scrivener format '{format_id}' uses chapter title prefixes that cannot be represented by one WIDE chapter heading rule"));
    }
    if separators.len() == 1 {
        let (kind, text) = separators.into_iter().next().expect("one separator");
        if matches!(
            kind.to_ascii_lowercase().as_str(),
            "text" | "custom" | "separator"
        ) && !text.trim().is_empty()
        {
            presentation.scene_separator = Some(text);
        } else if !matches!(kind.to_ascii_lowercase().as_str(), "none" | "") {
            warnings.push(format!("Scrivener scene separator kind '{kind}' is not represented in WIDE's text-separator setting"));
        }
    } else if separators.len() > 1 {
        warnings.push(format!("Scrivener format '{format_id}' uses multiple scene separators; WIDE left the single separator setting unchanged"));
    } else if let (Some(kind), Some(text)) = (
        format.text_between_separator_kind.as_deref(),
        format.text_between_separator.as_deref(),
    ) {
        if matches!(
            kind.to_ascii_lowercase().as_str(),
            "text" | "custom" | "separator"
        ) && !text.trim().is_empty()
        {
            presentation.scene_separator = Some(text.to_owned());
        } else if !matches!(kind.to_ascii_lowercase().as_str(), "none" | "") {
            warnings.push(format!("Scrivener format '{format_id}' scene separator kind '{kind}' is not represented in WIDE's text-separator setting"));
        }
    } else if format.text_between_separator_kind.is_some()
        || format.text_between_separator.is_some()
    {
        warnings.push(format!(
            "Scrivener format '{format_id}' has an incomplete format-level scene separator setting"
        ));
    }
    presentation.validate().map_err(AppError::Domain)?;
    warnings.sort();
    warnings.dedup();
    Ok(ScrivenerCompilePresentation {
        presentation,
        warnings,
    })
}

fn scrivener_layout_by_reference<'a>(
    format: &'a story_import::ScrivenerCompileFormatSettings,
    reference: &str,
) -> std::result::Result<Option<&'a story_import::ScrivenerCompileLayout>, ()> {
    if let Some(layout) = format.layouts.get(reference) {
        return Ok(Some(layout));
    }
    let mut matches = format
        .layouts
        .values()
        .filter(|layout| layout.name.as_deref() == Some(reference));
    let Some(layout) = matches.next() else {
        return Ok(None);
    };
    if matches.next().is_some() {
        return Err(());
    }
    Ok(Some(layout))
}

/// Translate the simple Scrivener title-prefix pattern used for sequential
/// chapter headings into WIDE's renderer-neutral chapter template. Scrivener
/// `$n` and `$t` are automatic counters; WIDE currently presents these as
/// decimal chapter numbers. More complex variable expressions remain visible
/// as import/profile warnings rather than being guessed.
fn scrivener_chapter_title_template(
    layout: &story_import::ScrivenerCompileLayout,
) -> Option<String> {
    let prefix = layout.title_prefix.as_deref().unwrap_or_default();
    let suffix = layout.title_suffix.as_deref().unwrap_or_default();
    if prefix.is_empty() && suffix.is_empty() {
        return None;
    }

    let source = format!("{prefix}{suffix}");
    let mut output = String::with_capacity(source.len());
    let mut remaining = source.as_str();
    let mut counters = 0usize;
    while let Some(open) = remaining.find("<$") {
        output.push_str(&remaining[..open]);
        let token_start = open + 2;
        let close = remaining[token_start..].find('>')? + token_start;
        let token = remaining[token_start..close].trim().to_ascii_lowercase();
        if matches!(token.as_str(), "n" | "t" | "n:chapter" | "t:chapter") {
            output.push_str("{number}");
            counters += 1;
        } else {
            return None;
        }
        remaining = &remaining[close + 1..];
    }
    output.push_str(remaining);
    if counters != 1 {
        return None;
    }

    let template = output.split_whitespace().collect::<Vec<_>>().join(" ");
    let presentation = story_document::CompilePresentation {
        chapter_title_template: Some(template.clone()),
        ..story_document::CompilePresentation::default()
    };
    presentation.validate().ok().map(|()| template)
}

/// Optional, per-book chronology behavior. Story-time fields remain stored even
/// while the feature is disabled; disabling it only suppresses timeline analysis
/// and any optional missing-time prompts.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChronologyPreferences {
    pub enabled: bool,
    pub prompt_for_missing_scene_time: bool,
    pub missing_scene_time_prompt_dismissed: bool,
    /// Exact fictional-calendar anchor. Scene StoryTime ticks are relative to
    /// this date and time; disabling chronology preserves this configuration.
    pub calendar_origin: Option<story_core::StoryCalendarOrigin>,
    pub deadlines: Vec<StoryDeadline>,
    pub active_deadline: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct StoryDeadline {
    pub name: String,
    /// Author-entered ISO calendar date/time, retained independently of the
    /// current anchor so changing a book's start does not corrupt the value.
    pub calendar_time: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct UnicodeHygienePolicyFile {
    version: u16,
    policy: story_core::unicode_hygiene::UnicodeHygienePolicy,
}

fn generated_xml_text(source: &str) -> std::result::Result<String, String> {
    use quick_xml::events::Event;

    let mut reader = quick_xml::Reader::from_str(source);
    reader.config_mut().trim_text(false);
    let mut text = String::new();
    loop {
        match reader.read_event() {
            Ok(Event::Start(event)) => {
                if matches!(event.local_name().as_ref(), b"p" | b"h" | b"li")
                    && !text.is_empty()
                    && !text.ends_with('\n')
                {
                    text.push('\n');
                }
            }
            Ok(Event::Empty(event)) => match event.local_name().as_ref() {
                b"br" | b"cr" => text.push('\n'),
                b"tab" => text.push('\t'),
                _ => {}
            },
            Ok(Event::Text(event)) => {
                let decoded = event
                    .xml_content(quick_xml::XmlVersion::Implicit1_0)
                    .map_err(|error| format!("decode generated XML text: {error}"))?;
                text.push_str(
                    &quick_xml::escape::unescape(&decoded)
                        .map_err(|error| format!("decode generated XML entity: {error}"))?,
                );
            }
            Ok(Event::GeneralRef(event)) => {
                let reference = event
                    .xml_content(quick_xml::XmlVersion::Implicit1_0)
                    .map_err(|error| format!("decode generated XML reference: {error}"))?;
                if let Some(character) = event
                    .resolve_char_ref()
                    .map_err(|error| format!("decode generated XML character: {error}"))?
                {
                    text.push(character);
                } else {
                    text.push_str(
                        &quick_xml::escape::unescape(&format!("&{reference};"))
                            .map_err(|error| format!("decode generated XML entity: {error}"))?,
                    );
                }
            }
            Ok(Event::End(event)) if matches!(event.local_name().as_ref(), b"p" | b"h" | b"li") => {
                if !text.ends_with('\n') {
                    text.push('\n');
                }
            }
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(error) => return Err(format!("parse generated XML: {error}")),
        }
    }
    Ok(text)
}

fn generated_text_payloads_with_extractors(
    format: story_document::CompileFormat,
    bytes: &[u8],
    pdf_extractor: &std::ffi::OsStr,
    ebook_extractor: &std::ffi::OsStr,
) -> std::result::Result<Vec<(String, String)>, String> {
    use std::io::Read;

    match format {
        story_document::CompileFormat::PlainText
        | story_document::CompileFormat::Markdown
        | story_document::CompileFormat::Latex => {
            let text = std::str::from_utf8(bytes)
                .map_err(|error| format!("generated text is not UTF-8: {error}"))?;
            Ok(vec![(format.extension().to_owned(), text.to_owned())])
        }
        story_document::CompileFormat::Html => {
            let xml = std::str::from_utf8(bytes)
                .map_err(|error| format!("generated HTML is not UTF-8: {error}"))?;
            Ok(vec![(
                format.extension().to_owned(),
                generated_xml_text(xml)?,
            )])
        }
        story_document::CompileFormat::Epub
        | story_document::CompileFormat::Docx
        | story_document::CompileFormat::Odt => {
            let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes))
                .map_err(|error| format!("open generated archive: {error}"))?;
            let mut payloads = Vec::new();
            for index in 0..archive.len() {
                let mut file = archive
                    .by_index(index)
                    .map_err(|error| format!("read generated archive entry: {error}"))?;
                let name = file.name().to_owned();
                let relevant = match format {
                    story_document::CompileFormat::Epub => {
                        name.ends_with(".xhtml") || name.ends_with(".html")
                    }
                    story_document::CompileFormat::Docx => matches!(
                        name.as_str(),
                        "word/document.xml" | "word/footnotes.xml" | "word/endnotes.xml"
                    ),
                    story_document::CompileFormat::Odt => name == "content.xml",
                    _ => false,
                };
                if relevant {
                    let mut xml = String::new();
                    file.read_to_string(&mut xml)
                        .map_err(|error| format!("read generated {name}: {error}"))?;
                    payloads.push((name, generated_xml_text(&xml)?));
                }
            }
            if payloads.is_empty() {
                return Err(format!(
                    "generated {} contains no readable manuscript text parts",
                    format.extension().to_ascii_uppercase()
                ));
            }
            Ok(payloads)
        }
        story_document::CompileFormat::Pdf | story_document::CompileFormat::TypstPdf => {
            match generated_pdf_text(bytes, pdf_extractor)? {
                Some(text) => Ok(vec![("generated.pdf".into(), text)]),
                None => Ok(Vec::new()),
            }
        }
        story_document::CompileFormat::Rtf => {
            let text = story_import::extract_rtf_text_for_validation(bytes)
                .map_err(|error| format!("extract generated RTF text: {error}"))?;
            Ok(vec![("generated.rtf".into(), text)])
        }
        story_document::CompileFormat::Azw3 | story_document::CompileFormat::Mobi => {
            let extension = format.extension();
            match generated_kindle_text(bytes, extension, ebook_extractor)? {
                Some(text) => Ok(vec![(format!("generated.{extension}"), text)]),
                None => Ok(Vec::new()),
            }
        }
    }
}

fn generated_kindle_text(
    bytes: &[u8],
    extension: &str,
    converter: &std::ffi::OsStr,
) -> std::result::Result<Option<String>, String> {
    use std::{io::Read, process::Command};

    let staging = tempfile::Builder::new()
        .prefix("wide-output-check-")
        .tempdir()
        .map_err(|error| format!("create private output-inspection directory: {error}"))?;
    let input_path = staging.path().join(format!("publication.{extension}"));
    let output_path = staging.path().join("publication.txt");
    let config_path = staging.path().join("calibre-config");
    std::fs::create_dir(&config_path)
        .map_err(|error| format!("create temporary Calibre settings directory: {error}"))?;
    std::fs::write(&input_path, bytes)
        .map_err(|error| format!("stage generated {extension} for local inspection: {error}"))?;

    let mut command = Command::new(converter);
    command
        .arg(&input_path)
        .arg(&output_path)
        .env("CALIBRE_CONFIG_DIRECTORY", &config_path);
    let output = match story_process::run_bounded(
        &mut command,
        None,
        story_process::ProcessLimits {
            timeout: std::time::Duration::from_secs(120),
            stdout_bytes: 1024 * 1024,
            stderr_bytes: 1024 * 1024,
        },
    ) {
        Ok(output) => output,
        Err(story_process::ProcessError::Launch(error))
            if error.kind() == std::io::ErrorKind::NotFound =>
        {
            return Ok(None);
        }
        Err(error) => return Err(format!("run local ebook-convert: {error}")),
    };
    if !output.status.success() {
        return Ok(None);
    }
    const MAX_EXTRACTED_TEXT_BYTES: u64 = 16 * 1024 * 1024;
    let mut bytes = Vec::new();
    std::fs::File::open(&output_path)
        .map_err(|error| format!("open local ebook-convert text output: {error}"))?
        .take(MAX_EXTRACTED_TEXT_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("read local ebook-convert text output: {error}"))?;
    if bytes.len() as u64 > MAX_EXTRACTED_TEXT_BYTES {
        return Err("local ebook-convert text output exceeded the 16 MiB inspection limit".into());
    }
    let text = String::from_utf8(bytes)
        .map_err(|error| format!("local ebook-convert text is not UTF-8: {error}"))?;
    Ok(Some(text))
}

fn generated_pdf_text(
    bytes: &[u8],
    extractor: &std::ffi::OsStr,
) -> std::result::Result<Option<String>, String> {
    use std::process::Command;

    let mut command = Command::new(extractor);
    command.args(["-enc", "UTF-8", "-", "-"]);
    let output = match story_process::run_bounded(
        &mut command,
        Some(bytes),
        story_process::ProcessLimits {
            timeout: std::time::Duration::from_secs(30),
            stdout_bytes: 16 * 1024 * 1024,
            stderr_bytes: 1024 * 1024,
        },
    ) {
        Ok(output) => output,
        Err(story_process::ProcessError::Launch(error))
            if error.kind() == std::io::ErrorKind::NotFound =>
        {
            return Ok(None);
        }
        Err(error) => return Err(format!("run local PDF text extractor: {error}")),
    };
    if !output.status.success() {
        return Err("local PDF text extraction failed".into());
    }
    let text = String::from_utf8(output.stdout)
        .map_err(|error| format!("local PDF text is not UTF-8: {error}"))?;
    Ok(Some(text))
}

fn validate_generated_unicode(
    artifact: &mut story_document::CompileArtifact,
    language: Option<&str>,
) -> Result<()> {
    validate_generated_unicode_with_pdf_extractor(
        artifact,
        language,
        std::ffi::OsStr::new("pdftotext"),
    )
}

fn validate_generated_unicode_with_pdf_extractor(
    artifact: &mut story_document::CompileArtifact,
    language: Option<&str>,
    pdf_extractor: &std::ffi::OsStr,
) -> Result<()> {
    validate_generated_unicode_with_extractors(
        artifact,
        language,
        pdf_extractor,
        std::ffi::OsStr::new("ebook-convert"),
    )
}

fn validate_generated_unicode_with_extractors(
    artifact: &mut story_document::CompileArtifact,
    language: Option<&str>,
    pdf_extractor: &std::ffi::OsStr,
    ebook_extractor: &std::ffi::OsStr,
) -> Result<()> {
    let payloads = generated_text_payloads_with_extractors(
        artifact.format,
        &artifact.bytes,
        pdf_extractor,
        ebook_extractor,
    )
    .map_err(|error| AppError::Domain(format!("could not validate generated text: {error}")))?;
    if payloads.is_empty() {
        let message = match artifact.format {
            story_document::CompileFormat::Pdf | story_document::CompileFormat::TypstPdf => {
                "Generated PDF text was not inspected because the local pdftotext utility is unavailable".to_owned()
            }
            story_document::CompileFormat::Azw3 | story_document::CompileFormat::Mobi => format!(
                "Generated {} text was not inspected because the optional local ebook-convert utility is unavailable or could not read the artifact",
                artifact.format.extension().to_ascii_uppercase()
            ),
            _ => format!(
                "Generated {} text was not inspected because this format has no text extractor",
                artifact.format.extension().to_ascii_uppercase()
            ),
        };
        artifact
            .diagnostics
            .push(story_document::CompileDiagnostic {
                code: "generated-text-validation-unavailable".into(),
                category: "generated-text-validation".into(),
                severity: story_document::DiagnosticSeverity::Information,
                effective_level: None,
                message,
                remediation_hint: Some(
                    "Use a local format validator or inspect the publication before release".into(),
                ),
                source_entity_id: None,
                source_range: None,
                generated_file: Some(artifact.format.extension().to_owned()),
                generated_line: None,
                suppressed_by: None,
                suppressed: false,
            });
        return Ok(());
    }

    for (file, text) in payloads {
        for finding in story_core::unicode_hygiene::inspect(&text, language) {
            let (severity, remediation_hint) = match finding.action {
                story_core::unicode_hygiene::HygieneAction::Review
                | story_core::unicode_hygiene::HygieneAction::Inspect => (
                    story_document::DiagnosticSeverity::Information,
                    "Review this generated character in context; it may be intentional",
                ),
                story_core::unicode_hygiene::HygieneAction::NormalizeLineEnding
                | story_core::unicode_hygiene::HygieneAction::ReplaceWithSpace
                | story_core::unicode_hygiene::HygieneAction::Remove => (
                    story_document::DiagnosticSeverity::Warning,
                    "Review the source and generated text; publication output is never normalised automatically",
                ),
            };
            artifact
                .diagnostics
                .push(story_document::CompileDiagnostic {
                    code: format!(
                        "generated-{}",
                        finding
                            .code_point
                            .to_ascii_lowercase()
                            .replace("u+", "u")
                            .replace(' ', "-")
                    ),
                    category: "generated-text-unicode-hygiene".into(),
                    severity,
                    effective_level: None,
                    message: format!(
                        "{} in generated output at text line {}, column {}",
                        finding.code_point, finding.line, finding.column
                    ),
                    remediation_hint: Some(remediation_hint.into()),
                    source_entity_id: None,
                    source_range: None,
                    generated_file: Some(file.clone()),
                    generated_line: u32::try_from(finding.line).ok(),
                    suppressed_by: None,
                    suppressed: false,
                });
        }
    }
    Ok(())
}

fn import_unicode_feedback(
    policy: story_core::unicode_hygiene::UnicodeInputPolicy,
    findings: usize,
    normalised: usize,
) -> Option<String> {
    match policy {
        story_core::unicode_hygiene::UnicodeInputPolicy::Preserve => None,
        story_core::unicode_hygiene::UnicodeInputPolicy::Review if findings > 0 => Some(format!(
            "Unicode review: {findings} unusual character occurrence(s) were preserved; use Tools > Inspect Unicode after import"
        )),
        story_core::unicode_hygiene::UnicodeInputPolicy::Normalise if normalised > 0 => {
            let remaining = findings.saturating_sub(normalised);
            Some(format!(
                "Unicode import policy applied {normalised} safe spacing change(s); {remaining} occurrence(s) remain for review"
            ))
        }
        story_core::unicode_hygiene::UnicodeInputPolicy::Normalise if findings > 0 => {
            Some(format!(
                "Unicode review: {findings} occurrence(s) need manual review; no safe automatic change was available"
            ))
        }
        _ => None,
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct ChronologyPreferencesFile {
    version: u16,
    preferences: ChronologyPreferences,
}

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
enum CompilePublishFailpoint {
    IntentWritten,
    OutputPublished(usize),
    CommitWritten,
}

fn compile_sha256(bytes: &[u8]) -> String {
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

fn sync_output_directory(path: &Path) -> Result<()> {
    fs::File::open(path)
        .and_then(|directory| directory.sync_all())
        .map_err(|error| {
            AppError::Domain(format!(
                "synchronize Compile output directory {}: {error}",
                path.display()
            ))
        })
}

fn compile_publication_journal_path(project_root: &Path) -> PathBuf {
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

fn write_project_file_atomically(path: &Path, bytes: &[u8]) -> Result<()> {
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

fn create_project_file_new(path: &Path, bytes: &[u8]) -> Result<()> {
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

fn analysis_report_directory(project_root: &Path) -> Result<PathBuf> {
    let hidden = project_root.join(".writers-ide");
    let directory = project_root.join(".writers-ide/reports");
    if let Ok(metadata) = fs::symlink_metadata(&hidden)
        && (metadata.file_type().is_symlink() || !metadata.is_dir())
    {
        return Err(AppError::Domain(
            "project metadata directory must be a real directory".into(),
        ));
    }
    if let Ok(metadata) = fs::symlink_metadata(&directory)
        && (metadata.file_type().is_symlink() || !metadata.is_dir())
    {
        return Err(AppError::Domain(
            "saved report directory must be a real project directory".into(),
        ));
    }
    Ok(directory)
}

fn analysis_report_slug(name: &str) -> Result<String> {
    let mut slug = String::new();
    let mut separator = false;
    for character in name.trim().chars() {
        if character.is_ascii_alphanumeric() {
            if separator && !slug.is_empty() {
                slug.push('-');
            }
            slug.push(character.to_ascii_lowercase());
            separator = false;
        } else {
            separator = true;
        }
        if slug.len() > 80 {
            return Err(AppError::Domain("saved report name is too long".into()));
        }
    }
    if slug.is_empty() {
        return Err(AppError::Domain(
            "saved report name must contain an ASCII letter or number".into(),
        ));
    }
    Ok(slug)
}

fn analysis_report_path(project_root: &Path, name: &str) -> Result<PathBuf> {
    Ok(analysis_report_directory(project_root)?
        .join(format!("{}.toml", analysis_report_slug(name)?)))
}

fn validate_saved_report_file(path: &Path) -> Result<()> {
    match fs::symlink_metadata(path) {
        Err(error) => Err(AppError::Domain(format!(
            "inspect saved report {}: {error}",
            path.display()
        ))),
        Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_file() => Err(
            AppError::Domain("saved report must be a regular project file".into()),
        ),
        Ok(_) => Ok(()),
    }
}

fn validate_compile_configuration_name(name: &str) -> Result<()> {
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

fn validate_managed_compile_output(name: &str, path: &str) -> Result<()> {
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

fn reject_project_symlink_components(root: &Path, relative: &str) -> Result<()> {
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

fn reject_absolute_symlink_components(path: &Path) -> Result<()> {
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

fn compile_source_map_bytes(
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

fn publish_compile_file_set(
    project_root: &Path,
    project_id: ProjectId,
    files: &[(PathBuf, Vec<u8>)],
) -> Result<()> {
    publish_compile_file_set_with_failpoint(project_root, project_id, files, None)
}

fn publish_compile_file_set_with_failpoint(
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

fn recover_compile_file_set(project_root: &Path, project_id: ProjectId) -> Result<Option<String>> {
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

fn copy_scrivener_source_tree(source: &Path, destination: &Path) -> Result<()> {
    fn copy_tree(source: &Path, destination: &Path) -> Result<()> {
        fs::create_dir(destination).map_err(|error| {
            AppError::Domain(format!("create Scrivener source snapshot: {error}"))
        })?;
        let mut entries = fs::read_dir(source)
            .map_err(|error| AppError::Domain(format!("read Scrivener source: {error}")))?
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(|error| AppError::Domain(format!("read Scrivener source entry: {error}")))?;
        entries.sort_by_key(|entry| entry.file_name());
        for entry in entries {
            let source_path = entry.path();
            let target_path = destination.join(entry.file_name());
            let kind = entry.file_type().map_err(|error| {
                AppError::Domain(format!("inspect Scrivener source entry: {error}"))
            })?;
            if kind.is_symlink() {
                return Err(AppError::Domain(format!(
                    "Scrivener source snapshots do not copy symlinks: {}",
                    source_path.display()
                )));
            }
            if kind.is_dir() {
                copy_tree(&source_path, &target_path)?;
            } else if kind.is_file() {
                fs::copy(&source_path, &target_path).map_err(|error| {
                    AppError::Domain(format!("copy Scrivener source file: {error}"))
                })?;
                fs::File::open(&target_path)
                    .and_then(|file| file.sync_all())
                    .map_err(|error| {
                        AppError::Domain(format!("sync Scrivener source snapshot: {error}"))
                    })?;
            } else {
                return Err(AppError::Domain(format!(
                    "unsupported Scrivener source entry: {}",
                    source_path.display()
                )));
            }
        }
        fs::File::open(destination)
            .and_then(|directory| directory.sync_all())
            .map_err(|error| {
                AppError::Domain(format!("sync Scrivener snapshot directory: {error}"))
            })?;
        Ok(())
    }

    if destination.exists() {
        return Err(AppError::Domain(format!(
            "Scrivener snapshot destination already exists: {}",
            destination.display()
        )));
    }
    let parent = destination
        .parent()
        .ok_or_else(|| AppError::Domain("Scrivener snapshot has no parent directory".into()))?;
    fs::create_dir_all(parent)
        .map_err(|error| AppError::Domain(format!("create import reference directory: {error}")))?;
    if let Err(error) = copy_tree(source, destination) {
        let _ = fs::remove_dir_all(destination);
        return Err(error);
    }
    Ok(())
}

#[derive(Clone, Debug, Serialize, Deserialize, Eq, PartialEq)]
#[serde(default)]
pub struct UserPreferences {
    /// Interface language is independent of manuscript language.
    pub ui_language: String,
    /// Applied to projects created through the default project creation flow.
    pub default_writing_language: String,
}

impl Default for UserPreferences {
    fn default() -> Self {
        Self {
            ui_language: "en".into(),
            default_writing_language: default_language_code(),
        }
    }
}

fn user_preferences_path() -> Option<PathBuf> {
    if let Some(config_home) = std::env::var_os("XDG_CONFIG_HOME") {
        return Some(PathBuf::from(config_home).join("writers-ide/preferences.toml"));
    }
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .map(|home| home.join(".config/writers-ide/preferences.toml"))
}

fn read_user_preferences_at(path: &Path) -> Result<UserPreferences> {
    let preferences = match fs::read_to_string(path) {
        Ok(text) => toml::from_str(&text)
            .map_err(|error| AppError::Preferences(format!("{}: {error}", path.display())))?,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => UserPreferences::default(),
        Err(error) => {
            return Err(AppError::Preferences(format!(
                "{}: {error}",
                path.display()
            )));
        }
    };
    if !is_valid_language_tag(&preferences.ui_language)
        || !is_valid_language_tag(&preferences.default_writing_language)
    {
        return Err(AppError::Preferences(format!(
            "{} contains an invalid BCP 47 language tag",
            path.display()
        )));
    }
    Ok(preferences)
}

fn write_user_preferences_at(path: &Path, preferences: &UserPreferences) -> Result<()> {
    if !is_valid_language_tag(&preferences.ui_language)
        || !is_valid_language_tag(&preferences.default_writing_language)
    {
        return Err(AppError::Domain(
            "preferences require valid BCP 47 language tags".into(),
        ));
    }
    let parent = path
        .parent()
        .ok_or_else(|| AppError::Preferences("preferences path has no parent".into()))?;
    fs::create_dir_all(parent).map_err(|error| AppError::Preferences(error.to_string()))?;
    let temporary = path.with_extension("toml.tmp");
    let bytes = toml::to_string_pretty(preferences)
        .map_err(|error| AppError::Preferences(error.to_string()))?;
    use std::io::Write;
    let mut file =
        fs::File::create(&temporary).map_err(|error| AppError::Preferences(error.to_string()))?;
    file.write_all(bytes.as_bytes())
        .and_then(|()| file.sync_all())
        .map_err(|error| AppError::Preferences(error.to_string()))?;
    fs::rename(&temporary, path).map_err(|error| AppError::Preferences(error.to_string()))?;
    Ok(())
}

fn escape_svg_text(value: &str) -> String {
    value
        .chars()
        .map(|ch| {
            if matches!(ch, '\t' | '\n' | '\r')
                || (ch >= '\u{20}' && ch != '\u{fffe}' && ch != '\u{ffff}')
            {
                ch
            } else {
                '\u{fffd}'
            }
        })
        .collect::<String>()
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('\"', "&quot;")
        .replace('\'', "&apos;")
}

/// Application façade: frontends use use cases here and never issue domain SQL.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EntityMentionAppearance {
    pub scene_id: SceneId,
    pub scene_title: String,
    pub mention: story_storage::DetectedMentionRecord,
}

pub struct WriterApp {
    store: ProjectStore,
    compile_recovery_notice: RefCell<Option<String>>,
    last_scene_merge_undo: Option<SceneMergeUndoState>,
    last_plugin_character_creation: Option<PluginCharacterCreationUndo>,
    last_plugin_character_association: Option<PluginCharacterAssociationUndo>,
    last_plugin_character_relationship: Option<PluginCharacterRelationshipUndo>,
    last_plugin_character_update: Option<PluginCharacterUpdateUndo>,
    last_plugin_custom_metadata: Option<PluginCustomMetadataUndo>,
}
impl WriterApp {
    /// Return externally changed manuscript text for read-only review. This
    /// does not reconcile the files with the database or alter conflict state.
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

    pub fn create_structural_node(
        &mut self,
        parent: Option<NodeId>,
        kind: NodeKind,
        title: &str,
        position: u32,
    ) -> Result<NodeId> {
        Ok(self.store.create_node(parent, kind, title, position)?)
    }
    pub fn archive_empty_structural_node(&mut self, id: NodeId) -> Result<()> {
        Ok(self.store.archive_empty_structural_node(id)?)
    }
    pub fn restore_archived_structural_node(&mut self, id: NodeId) -> Result<()> {
        Ok(self.store.restore_archived_structural_node(id)?)
    }
    pub fn archive_structural_subtree(&mut self, id: NodeId) -> Result<uuid::Uuid> {
        Ok(self.store.archive_structural_subtree(id)?)
    }
    pub fn remove_chapter_rehome_scenes(
        &mut self,
        chapter: NodeId,
        destination: Option<NodeId>,
    ) -> Result<uuid::Uuid> {
        Ok(self
            .store
            .remove_chapter_rehome_scenes(chapter, destination)?)
    }
    pub fn remove_chapter_rehome_scenes_and_prose(
        &mut self,
        chapter: NodeId,
        scene_destination: Option<NodeId>,
        prose_destination: Option<NodeId>,
    ) -> Result<uuid::Uuid> {
        Ok(self.store.remove_chapter_rehome_scenes_and_prose(
            chapter,
            scene_destination,
            prose_destination,
        )?)
    }
    pub fn promote_section_children(&mut self, section: NodeId) -> Result<uuid::Uuid> {
        Ok(self.store.promote_section_children(section)?)
    }
    pub fn promote_section_children_to(
        &mut self,
        section: NodeId,
        destination: Option<NodeId>,
    ) -> Result<uuid::Uuid> {
        Ok(self
            .store
            .promote_section_children_to(section, destination)?)
    }
    pub fn promote_section_children_and_rehome_prose(
        &mut self,
        section: NodeId,
        destination: Option<NodeId>,
        prose_destination: Option<NodeId>,
    ) -> Result<uuid::Uuid> {
        Ok(self.store.promote_section_children_to_and_rehome_prose(
            section,
            destination,
            prose_destination,
        )?)
    }
    pub fn restore_structural_subtree(&mut self, id: uuid::Uuid) -> Result<NodeId> {
        Ok(self.store.restore_structural_subtree(id)?)
    }
    pub fn restore_latest_structural_removal(&mut self, root: NodeId) -> Result<()> {
        Ok(self.store.restore_latest_structural_removal(root)?)
    }
    pub fn latest_structural_removal(
        &self,
        restored: bool,
    ) -> Result<Option<(uuid::Uuid, NodeId)>> {
        Ok(self.store.latest_structural_removal(restored)?)
    }
    pub fn redo_structural_removal(&mut self, id: uuid::Uuid) -> Result<NodeId> {
        Ok(self.store.redo_structural_removal(id)?)
    }
    pub fn latest_structural_batch_creation(
        &self,
        undone: bool,
    ) -> Result<Option<(uuid::Uuid, NodeId)>> {
        Ok(self.store.latest_structural_batch_creation(undone)?)
    }
    pub fn latest_structural_reorder(&self, undone: bool) -> Result<Option<uuid::Uuid>> {
        Ok(self.store.latest_structural_reorder(undone)?)
    }
    pub fn undo_structural_reorder(&mut self, id: uuid::Uuid) -> Result<()> {
        Ok(self.store.undo_structural_reorder(id)?)
    }
    pub fn redo_structural_reorder(&mut self, id: uuid::Uuid) -> Result<()> {
        Ok(self.store.redo_structural_reorder(id)?)
    }
    pub fn undo_structural_batch_creation(&mut self, id: uuid::Uuid) -> Result<NodeId> {
        Ok(self.store.undo_structural_batch_creation(id)?)
    }
    pub fn redo_structural_batch_creation(&mut self, id: uuid::Uuid) -> Result<NodeId> {
        Ok(self.store.redo_structural_batch_creation(id)?)
    }

    pub fn create_project_with_metadata(path: impl AsRef<Path>, project: &Project) -> Result<Self> {
        Ok(Self {
            store: ProjectStore::create_for(path, project)?,
            compile_recovery_notice: RefCell::new(None),
            last_scene_merge_undo: None,
            last_plugin_character_creation: None,
            last_plugin_character_association: None,
            last_plugin_character_relationship: None,
            last_plugin_character_update: None,
            last_plugin_custom_metadata: None,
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
    pub fn chronology_preferences(&self) -> Result<ChronologyPreferences> {
        let path = self
            .store
            .project_root()
            .join(".writers-ide/chronology.toml");
        let source = match fs::read_to_string(&path) {
            Ok(source) => source,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(ChronologyPreferences::default());
            }
            Err(error) => {
                return Err(AppError::Preferences(format!(
                    "read chronology preferences: {error}"
                )));
            }
        };
        let file: ChronologyPreferencesFile = toml::from_str(&source).map_err(|error| {
            AppError::Preferences(format!("invalid chronology preferences: {error}"))
        })?;
        if file.version != 1 {
            return Err(AppError::Preferences(format!(
                "unsupported chronology preferences version {}",
                file.version
            )));
        }
        Ok(file.preferences)
    }
    pub fn set_chronology_preferences(&mut self, preferences: ChronologyPreferences) -> Result<()> {
        if preferences.active_deadline.as_ref().is_some_and(|name| {
            !preferences
                .deadlines
                .iter()
                .any(|deadline| &deadline.name == name)
        }) {
            return Err(AppError::Domain(
                "active story deadline must name a configured deadline".into(),
            ));
        }
        if preferences
            .deadlines
            .iter()
            .any(|deadline| deadline.name.trim().is_empty())
        {
            return Err(AppError::Domain("story deadlines must have a name".into()));
        }
        let file = ChronologyPreferencesFile {
            version: 1,
            preferences,
        };
        let source = toml::to_string_pretty(&file).map_err(|error| {
            AppError::Preferences(format!("serialize chronology preferences: {error}"))
        })?;
        write_project_file_atomically(
            &self
                .store
                .project_root()
                .join(".writers-ide/chronology.toml"),
            source.as_bytes(),
        )
    }

    pub fn set_story_calendar_origin(
        &mut self,
        origin: story_core::StoryCalendarOrigin,
    ) -> Result<()> {
        let mut preferences = self.chronology_preferences()?;
        preferences.calendar_origin = Some(origin);
        preferences.enabled = true;
        self.set_chronology_preferences(preferences)
    }

    pub fn set_story_deadline(&mut self, deadline: StoryDeadline) -> Result<()> {
        let mut preferences = self.chronology_preferences()?;
        if let Some(existing) = preferences
            .deadlines
            .iter_mut()
            .find(|existing| existing.name == deadline.name)
        {
            *existing = deadline;
        } else {
            preferences.deadlines.push(deadline);
            preferences.deadlines.sort_by(|a, b| a.name.cmp(&b.name));
        }
        if preferences.active_deadline.is_none() {
            preferences.active_deadline =
                preferences.deadlines.first().map(|item| item.name.clone());
        }
        self.set_chronology_preferences(preferences)
    }
    pub fn unicode_hygiene_policy(
        &self,
    ) -> Result<story_core::unicode_hygiene::UnicodeHygienePolicy> {
        let path = self
            .store
            .project_root()
            .join(".writers-ide/unicode-hygiene.toml");
        let source = match fs::read_to_string(&path) {
            Ok(source) => source,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(story_core::unicode_hygiene::UnicodeHygienePolicy::default());
            }
            Err(error) => {
                return Err(AppError::Preferences(format!(
                    "read Unicode hygiene policy: {error}"
                )));
            }
        };
        let file: UnicodeHygienePolicyFile = toml::from_str(&source).map_err(|error| {
            AppError::Preferences(format!("invalid Unicode hygiene policy: {error}"))
        })?;
        if file.version != 1 {
            return Err(AppError::Preferences(format!(
                "unsupported Unicode hygiene policy version {}",
                file.version
            )));
        }
        file.policy.validate().map_err(AppError::Preferences)?;
        Ok(file.policy)
    }
    pub fn set_unicode_hygiene_policy(
        &mut self,
        policy: &story_core::unicode_hygiene::UnicodeHygienePolicy,
    ) -> Result<()> {
        policy.validate().map_err(AppError::Preferences)?;
        let file = UnicodeHygienePolicyFile {
            version: 1,
            policy: policy.clone(),
        };
        let source = toml::to_string_pretty(&file).map_err(|error| {
            AppError::Preferences(format!("serialize Unicode hygiene policy: {error}"))
        })?;
        write_project_file_atomically(
            &self
                .store
                .project_root()
                .join(".writers-ide/unicode-hygiene.toml"),
            source.as_bytes(),
        )
    }
    pub fn update_scene_story_time(
        &mut self,
        id: SceneId,
        start: StoryTime,
        end: StoryTime,
    ) -> Result<()> {
        let (start_boundary, end_boundary) = self.store.scene_interval_boundaries(id)?;
        self.update_scene_story_interval(
            id,
            StoryInterval {
                start,
                end,
                start_boundary,
                end_boundary,
            },
        )
    }
    pub fn update_scene_story_interval(
        &mut self,
        id: SceneId,
        interval: StoryInterval,
    ) -> Result<()> {
        Ok(self.store.update_scene_story_interval(id, interval)?)
    }
    pub fn scene_story_interval(&self, id: SceneId) -> Result<StoryInterval> {
        let scene = self.get_scene(id)?.scene;
        let (start_boundary, end_boundary) = self.store.scene_interval_boundaries(id)?;
        Ok(StoryInterval {
            start: scene.start_time,
            end: scene.end_time,
            start_boundary,
            end_boundary,
        })
    }
    pub fn should_prompt_for_missing_scene_time(&self, id: SceneId) -> Result<bool> {
        let preferences = self.chronology_preferences()?;
        if !preferences.enabled
            || !preferences.prompt_for_missing_scene_time
            || preferences.missing_scene_time_prompt_dismissed
        {
            return Ok(false);
        }
        let scene = self.get_scene(id)?.scene;
        Ok(scene.start_time.precision == TimePrecision::Unknown
            && scene.end_time.precision == TimePrecision::Unknown)
    }
    pub fn set_project_language(&mut self, language_code: &str) -> Result<()> {
        Ok(self.store.set_project_language(language_code)?)
    }
    pub fn set_scene_language(
        &mut self,
        scene_id: SceneId,
        language_code: Option<&str>,
    ) -> Result<()> {
        Ok(self.store.set_scene_language(scene_id, language_code)?)
    }
    pub fn tag_passage_language(
        &mut self,
        scene_id: SceneId,
        start_byte: u64,
        end_byte: u64,
        language_code: &str,
    ) -> Result<AnchorId> {
        Ok(self
            .store
            .tag_passage_language(scene_id, start_byte, end_byte, language_code)?)
    }
    pub fn list_passage_language_tags(
        &self,
        scene_id: SceneId,
    ) -> Result<Vec<story_storage::PassageLanguageRecord>> {
        Ok(self.store.list_passage_language_tags(scene_id)?)
    }
    pub fn remove_passage_language_tag(&mut self, anchor_id: AnchorId) -> Result<()> {
        Ok(self.store.remove_passage_language_tag(anchor_id)?)
    }
    pub fn set_project_word_count_policy(&mut self, policy: WordCountPolicy) -> Result<()> {
        Ok(self.store.set_project_word_count_policy(policy)?)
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
            last_scene_merge_undo: None,
            last_plugin_character_creation: None,
            last_plugin_character_association: None,
            last_plugin_character_relationship: None,
            last_plugin_character_update: None,
            last_plugin_custom_metadata: None,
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
    pub fn create_section(&mut self, title: &str, position: u32) -> Result<NodeId> {
        Ok(self
            .store
            .create_node(None, NodeKind::Section, title, position)?)
    }
    pub fn create_chapter(
        &mut self,
        parent: Option<NodeId>,
        title: &str,
        position: u32,
    ) -> Result<NodeId> {
        Ok(self
            .store
            .create_node(parent, NodeKind::Chapter, title, position)?)
    }
    pub fn create_structural_nodes_batch(
        &mut self,
        parent: Option<NodeId>,
        kind: NodeKind,
        titles: &[String],
        position: u32,
    ) -> Result<Vec<NodeId>> {
        Ok(self
            .store
            .create_nodes_batch(parent, kind, titles, position)?)
    }
    pub fn create_structural_nodes_batch_under_outline(
        &mut self,
        parent: story_storage::OutlineParent,
        kind: NodeKind,
        titles: &[String],
        position: u32,
    ) -> Result<Vec<NodeId>> {
        Ok(self
            .store
            .create_nodes_batch_under_outline(parent, kind, titles, position)?)
    }
    pub fn create_structural_nodes_batch_under_outline_with_synopses(
        &mut self,
        parent: story_storage::OutlineParent,
        kind: NodeKind,
        titles: &[String],
        synopses: &[Option<String>],
        position: u32,
    ) -> Result<Vec<NodeId>> {
        Ok(self.store.create_nodes_batch_under_outline_with_synopses(
            parent, kind, titles, synopses, position,
        )?)
    }
    /// Create a mixed sequence of structural siblings in one storage
    /// transaction and one persistent structural Undo/Redo operation.
    pub fn create_mixed_structural_nodes_batch_under_outline(
        &mut self,
        parent: story_storage::OutlineParent,
        items: &[(NodeKind, String, Option<String>)],
        position: u32,
    ) -> Result<Vec<NodeId>> {
        Ok(self
            .store
            .create_mixed_nodes_batch_under_outline(parent, items, position)?)
    }
    pub fn create_chapters_with_scenes_batch(
        &mut self,
        parent: Option<NodeId>,
        chapter_titles: &[String],
        scene_titles: &[Vec<String>],
        position: u32,
    ) -> Result<Vec<(NodeId, Vec<SceneId>)>> {
        Ok(self.store.create_chapters_with_scenes_batch(
            parent,
            chapter_titles,
            scene_titles,
            position,
        )?)
    }
    pub fn create_chapters_with_scenes_batch_under_outline(
        &mut self,
        parent: story_storage::OutlineParent,
        chapter_titles: &[String],
        scene_titles: &[Vec<String>],
        position: u32,
    ) -> Result<Vec<(NodeId, Vec<SceneId>)>> {
        Ok(self.store.create_chapters_with_scenes_batch_under_outline(
            parent,
            chapter_titles,
            scene_titles,
            position,
        )?)
    }
    pub fn move_structural_node(
        &mut self,
        node: NodeId,
        parent: Option<NodeId>,
        position: u32,
    ) -> Result<()> {
        Ok(self.store.move_node(node, parent, position)?)
    }
    pub fn move_structural_node_with_history(
        &mut self,
        node: NodeId,
        parent: Option<NodeId>,
        position: u32,
    ) -> Result<()> {
        Ok(self.store.move_node_with_history(node, parent, position)?)
    }
    pub fn move_structural_node_to_scene(
        &mut self,
        node: NodeId,
        parent: SceneId,
        position: u32,
    ) -> Result<()> {
        Ok(self.store.move_node_to_scene(node, parent, position)?)
    }
    pub fn move_structural_node_to_scene_with_history(
        &mut self,
        node: NodeId,
        parent: SceneId,
        position: u32,
    ) -> Result<()> {
        Ok(self
            .store
            .move_node_to_scene_with_history(node, parent, position)?)
    }
    pub fn move_outline_selection_one_position(
        &mut self,
        selection: &[story_storage::OutlineItemIdentity],
        move_down: bool,
    ) -> Result<usize> {
        Ok(self
            .store
            .move_outline_selection_one_position(selection, move_down)?)
    }
    pub fn group_outline_items(
        &mut self,
        title: &str,
        selection: &[story_storage::OutlineItemIdentity],
    ) -> Result<(uuid::Uuid, NodeId)> {
        Ok(self.store.group_outline_items(title, selection)?)
    }
    pub fn ungroup_outline_group(&mut self, group: NodeId) -> Result<uuid::Uuid> {
        Ok(self.store.ungroup_outline_group(group)?)
    }
    pub fn latest_outline_group(&self, undone: bool) -> Result<Option<(uuid::Uuid, NodeId)>> {
        Ok(self.store.latest_outline_group(undone)?)
    }
    pub fn undo_outline_group(&mut self, operation: uuid::Uuid) -> Result<NodeId> {
        Ok(self.store.undo_outline_group(operation)?)
    }
    pub fn redo_outline_group(&mut self, operation: uuid::Uuid) -> Result<NodeId> {
        Ok(self.store.redo_outline_group(operation)?)
    }
    pub fn duplicate_structural_node(&mut self, node: NodeId) -> Result<NodeId> {
        Ok(self.store.duplicate_structural_node(node)?)
    }
    /// Duplicate a set of independent Outline roots as one author operation.
    ///
    /// Source documents are loaded before the first copy is written, so stale
    /// or unreadable source content cannot leave a partial result. If a later
    /// copy still fails (for example, because storage rejects a write), copies
    /// already created by this call are moved to recoverable Removed Documents
    /// before the error is returned. Existing author content is never removed.
    pub fn duplicate_outline_items(
        &mut self,
        items: &[story_storage::OutlineItemIdentity],
    ) -> Result<Vec<story_storage::OutlineItemIdentity>> {
        if items.is_empty() {
            return Err(AppError::Domain(
                "select at least one Outline item to duplicate".into(),
            ));
        }
        let all_nodes = self.store.list_structural_nodes()?;
        let all_scenes = self.store.list_scene_placement_summaries(false)?;
        let all_units = self.store.list_content_units(false)?;
        let mut unique = std::collections::HashSet::new();
        for item in items {
            if !unique.insert(*item) {
                return Err(AppError::Domain(
                    "the same Outline item was selected more than once".into(),
                ));
            }
            match item {
                story_storage::OutlineItemIdentity::Structural(id) => {
                    if !all_nodes.iter().any(|node| node.id == *id) {
                        return Err(AppError::Domain(format!(
                            "selected structural item {id} no longer exists; nothing was duplicated"
                        )));
                    }
                }
                story_storage::OutlineItemIdentity::Scene(id) => {
                    self.store.get_scene(*id)?;
                }
            }
        }

        // Preflight every selected subtree's stored text before any mutation.
        // This catches missing/corrupt managed manuscript files across later
        // selections before the first copy is created.
        let mut node_ids = std::collections::HashSet::<NodeId>::new();
        let mut scene_ids = std::collections::HashSet::<SceneId>::new();
        for item in items {
            match item {
                story_storage::OutlineItemIdentity::Structural(root) => {
                    node_ids.insert(*root);
                }
                story_storage::OutlineItemIdentity::Scene(root) => {
                    scene_ids.insert(*root);
                }
            }
        }
        loop {
            let before_nodes = node_ids.len();
            let before_scenes = scene_ids.len();
            for node in &all_nodes {
                if node
                    .parent_id
                    .is_some_and(|parent| node_ids.contains(&parent))
                    || node
                        .parent_scene_id
                        .is_some_and(|parent| scene_ids.contains(&parent))
                {
                    node_ids.insert(node.id);
                }
            }
            for scene in &all_scenes {
                if scene
                    .parent_id
                    .is_some_and(|parent| node_ids.contains(&parent))
                    || scene
                        .parent_scene_id
                        .is_some_and(|parent| scene_ids.contains(&parent))
                {
                    scene_ids.insert(scene.scene_id);
                }
            }
            if node_ids.len() == before_nodes && scene_ids.len() == before_scenes {
                break;
            }
        }
        for id in &scene_ids {
            self.store.load_text(*id)?;
        }
        for unit in &all_units {
            if unit
                .parent_id
                .is_some_and(|parent| node_ids.contains(&parent))
            {
                self.store.load_content_unit_text(unit.id)?;
            }
        }

        let mut copies = Vec::with_capacity(items.len());
        let group_structural_history = items.len() > 1
            && items
                .iter()
                .all(|item| matches!(item, story_storage::OutlineItemIdentity::Structural(_)));
        let mut structural_history = Vec::with_capacity(items.len());
        for item in items {
            let result = match item {
                story_storage::OutlineItemIdentity::Structural(id) => self
                    .store
                    .duplicate_structural_node(*id)
                    .map(story_storage::OutlineItemIdentity::Structural)
                    .map_err(AppError::from),
                story_storage::OutlineItemIdentity::Scene(id) => self
                    .store
                    .duplicate_scene(*id)
                    .map(story_storage::OutlineItemIdentity::Scene)
                    .map_err(AppError::from),
            };
            match result {
                Ok(copy) => {
                    if group_structural_history {
                        match self.store.latest_structural_batch_creation(false) {
                            Ok(Some((history, root)))
                                if copy == story_storage::OutlineItemIdentity::Structural(root) =>
                            {
                                structural_history.push(history);
                            }
                            Ok(_) => {}
                            Err(error) => {
                                copies.push(copy);
                                let rollback_errors = copies
                                    .iter()
                                    .rev()
                                    .filter_map(|copy| match copy {
                                        story_storage::OutlineItemIdentity::Structural(id) => {
                                            self.store.archive_structural_subtree(*id).err().map(
                                                |rollback_error| {
                                                    format!("{copy:?}: {rollback_error}")
                                                },
                                            )
                                        }
                                        story_storage::OutlineItemIdentity::Scene(_) => None,
                                    })
                                    .collect::<Vec<_>>();
                                return if rollback_errors.is_empty() {
                                    Err(AppError::Domain(format!(
                                        "Outline items were copied, but creation history could not be read; copies were moved to recoverable Removed Documents: {error}"
                                    )))
                                } else {
                                    Err(AppError::Domain(format!(
                                        "Outline copy history could not be read ({error}); rollback was incomplete for {}. The copies remain recoverable and were not deleted.",
                                        rollback_errors.join(", ")
                                    )))
                                };
                            }
                        }
                    }
                    copies.push(copy);
                }
                Err(error) => {
                    let mut rollback_errors = Vec::new();
                    for copy in copies.iter().rev() {
                        let rollback = match copy {
                            story_storage::OutlineItemIdentity::Structural(id) => {
                                self.store.archive_structural_subtree(*id).map(|_| ())
                            }
                            story_storage::OutlineItemIdentity::Scene(id) => {
                                self.store.archive_scene(*id)
                            }
                        };
                        if let Err(rollback_error) = rollback {
                            rollback_errors.push(format!("{copy:?}: {rollback_error}"));
                        }
                    }
                    return if rollback_errors.is_empty() {
                        Err(AppError::Domain(format!(
                            "Outline duplication failed and earlier copies were moved to recoverable Removed Documents: {error}"
                        )))
                    } else {
                        Err(AppError::Domain(format!(
                            "Outline duplication failed ({error}); rollback was incomplete for {}. The copies remain recoverable and were not deleted.",
                            rollback_errors.join(", ")
                        )))
                    };
                }
            }
        }
        if group_structural_history
            && structural_history.len() == copies.len()
            && let Err(error) = self
                .store
                .merge_structural_batch_creation_history(&structural_history)
        {
            let mut rollback_errors = Vec::new();
            for copy in copies.iter().rev() {
                if let story_storage::OutlineItemIdentity::Structural(id) = copy
                    && let Err(rollback_error) = self.store.archive_structural_subtree(*id)
                {
                    rollback_errors.push(format!("{copy:?}: {rollback_error}"));
                }
            }
            return if rollback_errors.is_empty() {
                Err(AppError::Domain(format!(
                    "Outline items were duplicated but their Undo history could not be grouped; the copies were moved to recoverable Removed Documents: {error}"
                )))
            } else {
                Err(AppError::Domain(format!(
                    "Outline history grouping failed ({error}); rollback was incomplete for {}. The copies remain recoverable and were not deleted.",
                    rollback_errors.join(", ")
                )))
            };
        }
        Ok(copies)
    }
    pub fn create_scene(&mut self, chapter: NodeId, title: &str, position: u32) -> Result<SceneId> {
        Ok(self.store.create_scene(chapter, position, title)?)
    }
    pub fn create_book_scene(&mut self, title: &str, position: u32) -> Result<SceneId> {
        Ok(self.store.create_book_scene(position, title)?)
    }
    pub fn create_scene_under_scene(
        &mut self,
        parent: SceneId,
        title: &str,
        position: u32,
    ) -> Result<SceneId> {
        Ok(self
            .store
            .create_scene_under_scene(parent, position, title)?)
    }
    pub fn create_structural_node_under_scene(
        &mut self,
        parent: SceneId,
        kind: NodeKind,
        title: &str,
        position: u32,
    ) -> Result<NodeId> {
        Ok(self
            .store
            .create_node_under_scene(parent, kind, title, position)?)
    }
    pub fn duplicate_scene(&mut self, scene: SceneId) -> Result<SceneId> {
        Ok(self.store.duplicate_scene(scene)?)
    }
    /// Split one Scene's canonical manuscript source at a UTF-8 boundary and
    /// create the trailing passage as a new adjacent Scene. The copied Scene
    /// starts with the source's associations and planning metadata; an explicit
    /// word target is divided in proportion to each passage's word count. A
    /// revision snapshot preserves the complete pre-split source. If either
    /// write fails, rollback restores the source before the new Scene is
    /// archived; if rollback cannot complete, both records remain available.
    pub fn split_scene_document(
        &mut self,
        scene: SceneId,
        expected_hash: &str,
        split_byte: usize,
        new_title: &str,
        prefix: &str,
        suffix: &str,
    ) -> Result<(SceneId, String, String)> {
        let title = new_title.trim();
        if title.is_empty() {
            return Err(AppError::Domain(
                "enter a title for the new Scene before splitting".into(),
            ));
        }
        let (current, current_hash) = self.load_scene_text(scene)?;
        if current_hash != expected_hash {
            return Err(StorageError::Conflict(
                "the source Scene changed before it could be split".into(),
            )
            .into());
        }
        if split_byte > current.len() || !current.is_char_boundary(split_byte) {
            return Err(AppError::Domain(
                "the split position is not a valid UTF-8 boundary".into(),
            ));
        }
        let Some(retained_len) = prefix.len().checked_add(suffix.len()) else {
            return Err(AppError::Domain(
                "the source text no longer matches the requested split".into(),
            ));
        };
        if retained_len > current.len() {
            return Err(AppError::Domain(
                "the source text no longer matches the requested split".into(),
            ));
        }
        let removed_len = current.len() - retained_len;
        let prefix_end = split_byte.checked_sub(removed_len);
        if prefix_end.is_none_or(|end| {
            end > current.len()
                || !current.is_char_boundary(end)
                || !current.is_char_boundary(split_byte)
                || current.get(..end) != Some(prefix)
                || current.get(split_byte..) != Some(suffix)
        }) {
            return Err(AppError::Domain(
                "the source text no longer matches the requested split".into(),
            ));
        }

        let mut source_metadata = self.get_scene_metadata(scene)?;
        let original_target = source_metadata.target_words;
        let word_count_policy = self.effective_scene_word_count_policy(scene)?;
        let target_allocations = original_target.map(|target| {
            let prefix_words = u128::from(story_core::count_words_with_policy(
                prefix,
                word_count_policy,
            ));
            let suffix_words = u128::from(story_core::count_words_with_policy(
                suffix,
                word_count_policy,
            ));
            let total_words = prefix_words + suffix_words;
            let target = u128::from(target);
            // With no prose there is no proportional weight. Keep the
            // deterministic remainder on the original identity.
            let original_allocation = target
                .checked_mul(prefix_words)
                .and_then(|weighted| weighted.checked_div(total_words))
                .unwrap_or(target - target / 2);
            let continued_allocation = target - original_allocation;
            (original_allocation as u64, continued_allocation as u64)
        });

        self.create_snapshot(scene, "Before splitting Scene document")?;
        let copy = self.duplicate_scene(scene)?;
        let operation = (|| -> Result<(String, String)> {
            let mut metadata = self.get_scene_metadata(copy)?;
            metadata.title = title.to_owned();
            metadata.target_words = target_allocations.map(|(_, continued)| continued);
            self.update_scene_metadata(&metadata)?;

            if let Some((original, _)) = target_allocations {
                source_metadata.target_words = Some(original);
                self.update_scene_metadata(&source_metadata)?;
            }

            let (_, copy_hash) = self.load_scene_text(copy)?;
            let suffix_hash = self.save_scene_text(copy, Some(&copy_hash), suffix)?;
            let prefix_hash = self.save_scene_text(scene, Some(expected_hash), prefix)?;
            Ok((prefix_hash, suffix_hash))
        })();
        match operation {
            Ok((prefix_hash, suffix_hash)) => Ok((copy, prefix_hash, suffix_hash)),
            Err(error) => {
                let restore = (|| -> Result<()> {
                    let (saved_source, saved_hash) = self.load_scene_text(scene)?;
                    // Only roll back a source write made by this operation.
                    // If another writer changed the source after the split
                    // began, preserve that content and retain both records.
                    if saved_source == prefix {
                        self.save_scene_text(scene, Some(&saved_hash), &current)?;
                    } else if saved_source != current {
                        return Err(StorageError::Conflict(
                            "the source Scene changed during split rollback; both records were retained"
                                .into(),
                        )
                        .into());
                    }
                    if let Some((original_target, split_target)) = target_allocations {
                        let current_metadata = self.get_scene_metadata(scene)?;
                        if current_metadata.target_words == Some(split_target) {
                            self.update_scene_target_words(&[scene], Some(original_target))?;
                        } else if current_metadata.target_words != Some(original_target) {
                            return Err(StorageError::Conflict(
                                "the source Scene word budget changed during split rollback; both records were retained"
                                    .into(),
                            )
                            .into());
                        }
                    }
                    Ok(())
                })();
                if let Err(restore_error) = restore {
                    return Err(AppError::Domain(format!(
                        "Scene split did not complete ({error}); the pre-split snapshot remains available, and rollback did not complete ({restore_error}). Both Scene records were retained for recovery."
                    )));
                }
                if let Err(cleanup_error) = self.archive_scene(copy) {
                    return Err(AppError::Domain(format!(
                        "Scene split did not complete ({error}); the source was restored, but the generated recovery Scene could not be archived ({cleanup_error})"
                    )));
                }
                Err(error)
            }
        }
    }

    /// Summarize metadata conflicts that require explicit author consent before
    /// the first selected Scene's values become the surviving document values.
    pub fn scene_merge_conflicts(&self, scenes: &[SceneId]) -> Result<Vec<String>> {
        let records = self.contiguous_scene_merge_records(scenes)?;
        let first = &records[0].scene;
        let mut conflicts = Vec::new();
        for record in records.iter().skip(1) {
            let other = &record.scene;
            for (label, differs) in [
                (
                    "synopsis",
                    !first.synopsis.is_empty()
                        && !other.synopsis.is_empty()
                        && first.synopsis != other.synopsis,
                ),
                ("status", first.status != other.status),
                (
                    "purpose",
                    !first.purpose.is_empty()
                        && !other.purpose.is_empty()
                        && first.purpose != other.purpose,
                ),
                (
                    "goal",
                    !first.goal.is_empty() && !other.goal.is_empty() && first.goal != other.goal,
                ),
                (
                    "outcome",
                    !first.outcome.is_empty()
                        && !other.outcome.is_empty()
                        && first.outcome != other.outcome,
                ),
                (
                    "story start/end time",
                    ((!first.start_time.eq(&story_core::StoryTime::unknown())
                        && !other.start_time.eq(&story_core::StoryTime::unknown())
                        && first.start_time != other.start_time)
                        || (!first.end_time.eq(&story_core::StoryTime::unknown())
                            && !other.end_time.eq(&story_core::StoryTime::unknown())
                            && first.end_time != other.end_time)),
                ),
                (
                    "POV character",
                    first.pov_character.is_some()
                        && other.pov_character.is_some()
                        && first.pov_character != other.pov_character,
                ),
                (
                    "start/end location",
                    (first.start_location.is_some()
                        && other.start_location.is_some()
                        && first.start_location != other.start_location)
                        || (first.end_location.is_some()
                            && other.end_location.is_some()
                            && first.end_location != other.end_location),
                ),
                (
                    "language",
                    first.language_code.is_some()
                        && other.language_code.is_some()
                        && first.language_code != other.language_code,
                ),
                (
                    "word-count policy",
                    first.word_count_policy.is_some()
                        && other.word_count_policy.is_some()
                        && first.word_count_policy != other.word_count_policy,
                ),
                (
                    "publication inclusion",
                    self.scene_is_included(first.id)? != self.scene_is_included(other.id)?,
                ),
            ] {
                if differs {
                    conflicts.push(label.to_owned());
                }
            }
        }

        let first_characters = self.scene_character_participation(first.id)?;
        let mut characters = first_characters.clone();
        let first_plots = self.scene_plotline_links(first.id)?;
        let mut plots = first_plots.clone();
        let first_events = self.scene_event_links(first.id)?;
        let mut events = first_events.clone();
        let first_fields = self.scene_custom_field_values(first.id)?;
        let mut custom_values = first_fields;
        let mut first_pov = first_characters
            .iter()
            .find_map(|(character, role)| (*role == ParticipationRole::Pov).then_some(*character));
        for record in records.iter().skip(1) {
            for character in self.scene_character_participation(record.scene.id)? {
                if character.1 == ParticipationRole::Pov {
                    if first_pov.is_some_and(|pov| pov != character.0) {
                        conflicts.push("POV character".into());
                    } else if first_pov.is_none() {
                        first_pov = Some(character.0);
                    }
                }
                if let Some((_, role)) = characters.iter().find(|entry| entry.0 == character.0) {
                    if *role != character.1 {
                        conflicts.push("character participation roles".into());
                    }
                } else {
                    characters.push(character);
                }
            }
            for plot in self.scene_plotline_links(record.scene.id)? {
                if let Some(existing) = plots
                    .iter()
                    .find(|entry| entry.plotline_id == plot.plotline_id)
                {
                    if existing.role != plot.role
                        || existing.share_basis_points != plot.share_basis_points
                    {
                        conflicts.push("plotline roles or word shares".into());
                    }
                } else {
                    plots.push(plot);
                }
            }
            for event in self.scene_event_links(record.scene.id)? {
                if let Some(existing) = events.iter().find(|entry| entry.0 == event.0) {
                    if existing.1 != event.1 {
                        conflicts.push("story-event relationships".into());
                    }
                } else {
                    events.push(event);
                }
            }
            let other_fields = self.scene_custom_field_values(record.scene.id)?;
            for (definition, value) in other_fields {
                if let Some((_, existing)) = custom_values
                    .iter_mut()
                    .find(|(candidate, _)| candidate.id == definition.id)
                {
                    if let (
                        Some(FieldValue::EntityRefs(current)),
                        Some(FieldValue::EntityRefs(additional)),
                    ) = (existing.as_mut(), value.as_ref())
                    {
                        for target in additional {
                            if !current.contains(target) {
                                current.push(target.clone());
                            }
                        }
                    } else if existing.is_some() && value.is_some() && existing != &value {
                        conflicts.push(format!("custom metadata: {}", definition.name));
                    }
                } else {
                    custom_values.push((definition, value));
                }
            }
        }
        conflicts.sort();
        conflicts.dedup();
        Ok(conflicts)
    }

    /// Merge adjacent sibling Scenes in manuscript order. The first Scene
    /// keeps its stable identity. Source Scenes are archived, not hard-deleted,
    /// and a pre-merge snapshot is created for each document. When conflicts
    /// exist, callers must obtain explicit author consent to retain the first
    /// Scene's conflicting values. Distinct character, plotline, event and
    /// custom entity-reference associations are combined.
    pub fn merge_scene_documents(
        &mut self,
        scenes: &[SceneId],
        expected_hashes: &[String],
        keep_first_conflicts: bool,
    ) -> Result<SceneId> {
        self.merge_scene_documents_with_hook(scenes, expected_hashes, keep_first_conflicts, |_| {
            Ok(())
        })
    }

    /// Reverse the most recently completed Scene merge while its resulting
    /// manuscript and metadata are unchanged. The archive records and the
    /// pre-merge snapshots remain the durable recovery path after this
    /// process exits; this operation provides immediate, conflict-checked
    /// Ctrl+Z behavior in the current session.
    pub fn has_scene_merge_undo(&self) -> bool {
        self.last_scene_merge_undo
            .as_ref()
            .is_some_and(|undo| undo.applied)
    }

    pub fn has_scene_merge_redo(&self) -> bool {
        self.last_scene_merge_undo
            .as_ref()
            .is_some_and(|undo| !undo.applied)
    }

    pub fn undo_last_scene_merge(&mut self) -> Result<Option<SceneId>> {
        let Some(undo) = self.last_scene_merge_undo.clone() else {
            return Ok(None);
        };
        if !undo.applied {
            return Ok(None);
        }
        if !self.scene_merge_matches_undo(&undo)? {
            return Err(AppError::Domain(
                "the merged Scene changed after the merge; Undo was not applied, and the archived source Scenes remain available for recovery".into(),
            ));
        }
        let records = self.list_scenes(true)?;
        if undo.archived_sources.iter().any(|source| {
            !records
                .iter()
                .any(|record| record.scene.id == *source && record.scene.archived)
        }) {
            return Err(AppError::Domain(
                "an archived source Scene changed state after the merge; Undo was not applied"
                    .into(),
            ));
        }
        self.rollback_scene_merge(&undo.archived_sources, &undo.checkpoint)?;
        if let Some(undo) = self.last_scene_merge_undo.as_mut() {
            undo.applied = false;
        }
        Ok(Some(undo.checkpoint.primary))
    }

    pub fn redo_last_scene_merge(&mut self) -> Result<Option<SceneId>> {
        let Some(undo) = self.last_scene_merge_undo.clone() else {
            return Ok(None);
        };
        if undo.applied {
            return Ok(None);
        }
        if !self.scene_merge_matches_original(&undo)? {
            return Err(AppError::Domain(
                "a Scene changed after merge Undo; Redo was not applied".into(),
            ));
        }
        let hashes = undo
            .scene_ids
            .iter()
            .map(|scene| self.load_scene_text(*scene).map(|(_, hash)| hash))
            .collect::<Result<Vec<_>>>()?;
        self.merge_scene_documents(&undo.scene_ids, &hashes, true)
            .map(Some)
    }

    fn scene_merge_matches_undo(&self, undo: &SceneMergeUndoState) -> Result<bool> {
        let primary = undo.checkpoint.primary;
        let (text, _) = self.load_scene_text(primary)?;
        let metadata = self.get_scene_metadata(primary)?;
        if text != undo.checkpoint.merged_text
            || !scene_merge_metadata_matches(&metadata, &undo.merged_metadata)
            || self.scene_character_participation(primary)? != undo.merged_characters
            || !scene_plotlines_match(&self.scene_plotline_links(primary)?, &undo.merged_plots)
            || self.scene_event_links(primary)? != undo.merged_events
            || !custom_field_values_match(
                &self.scene_custom_field_values(primary)?,
                &undo.merged_custom,
            )
            || self.scene_is_included(primary)? != undo.included
        {
            return Ok(false);
        }
        Ok(true)
    }

    fn scene_merge_matches_original(&self, undo: &SceneMergeUndoState) -> Result<bool> {
        let primary = undo.checkpoint.primary;
        let (text, _) = self.load_scene_text(primary)?;
        let metadata = self.get_scene_metadata(primary)?;
        if text != undo.checkpoint.original_text
            || !scene_merge_metadata_matches(&metadata, &undo.checkpoint.metadata)
            || self.scene_character_participation(primary)? != undo.checkpoint.characters
            || !scene_plotlines_match(&self.scene_plotline_links(primary)?, &undo.checkpoint.plots)
            || self.scene_event_links(primary)? != undo.checkpoint.events
            || !custom_field_values_match(
                &self.scene_custom_field_values(primary)?,
                &undo.checkpoint.custom,
            )
            || self.scene_is_included(primary)? != undo.included
        {
            return Ok(false);
        }
        for source in &undo.source_states {
            if !self.scene_merge_source_state_matches(source)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn scene_merge_source_state_matches(&self, expected: &SceneMergeSceneState) -> Result<bool> {
        let Some(record) = self
            .list_scenes(true)?
            .into_iter()
            .find(|record| record.scene.id == expected.metadata.id)
        else {
            return Ok(false);
        };
        let (text, _) = self.load_scene_text(expected.metadata.id)?;
        Ok(!record.scene.archived
            && scene_merge_metadata_matches(&record.scene, &expected.metadata)
            && text == expected.text
            && record.chapter_id == expected.chapter_id
            && record.parent_scene_id == expected.parent_scene_id
            && record.position == expected.position
            && self.scene_character_participation(expected.metadata.id)? == expected.characters
            && scene_plotlines_match(
                &self.scene_plotline_links(expected.metadata.id)?,
                &expected.plots,
            )
            && self.scene_event_links(expected.metadata.id)? == expected.events
            && custom_field_values_match(
                &self.scene_custom_field_values(expected.metadata.id)?,
                &expected.custom,
            )
            && self.scene_is_included(expected.metadata.id)? == expected.included)
    }

    fn merge_scene_documents_with_hook(
        &mut self,
        scenes: &[SceneId],
        expected_hashes: &[String],
        keep_first_conflicts: bool,
        mut after_mutation: impl FnMut(&str) -> Result<()>,
    ) -> Result<SceneId> {
        let records = self.contiguous_scene_merge_records(scenes)?;
        if expected_hashes.len() != records.len() {
            return Err(AppError::Domain(
                "the selected Scenes changed before merge".into(),
            ));
        }
        let conflicts = self.scene_merge_conflicts(scenes)?;
        if !conflicts.is_empty() && !keep_first_conflicts {
            return Err(AppError::Domain(format!(
                "resolve or explicitly keep the first Scene's conflicting values: {}",
                conflicts.join(", ")
            )));
        }
        for (record, expected) in records.iter().zip(expected_hashes) {
            if record.content_hash != *expected {
                return Err(StorageError::Conflict(
                    "a selected Scene changed before the merge could begin".into(),
                )
                .into());
            }
        }

        let primary = records[0].scene.id;
        let original_metadata = records[0].scene.clone();
        let original_characters = self.scene_character_participation(primary)?;
        let original_plots = self.scene_plotline_links(primary)?;
        let original_events = self.scene_event_links(primary)?;
        let original_custom = self.scene_custom_field_values(primary)?;
        let mut texts = Vec::with_capacity(records.len());
        for record in &records {
            let (text, hash) = self.load_scene_text(record.scene.id)?;
            if hash != record.content_hash {
                return Err(StorageError::Conflict(
                    "a selected Scene changed while preparing the merge".into(),
                )
                .into());
            }
            texts.push(text);
            self.create_snapshot(record.scene.id, "Before merging Scene documents")?;
        }
        let merged_text = texts
            .iter()
            .filter(|text| !text.is_empty())
            .cloned()
            .collect::<Vec<_>>()
            .join("\n\n");
        let checkpoint = SceneMergeCheckpoint {
            primary,
            metadata: original_metadata,
            original_text: texts[0].clone(),
            merged_text: merged_text.clone(),
            characters: original_characters,
            plots: original_plots,
            events: original_events.clone(),
            custom: original_custom.clone(),
        };

        let mut characters: Vec<(CharacterId, ParticipationRole)> = Vec::new();
        let mut plots = Vec::new();
        let mut events = original_events.clone();
        let mut custom = original_custom.clone();
        for record in &records {
            for character in self.scene_character_participation(record.scene.id)? {
                if let Some(index) = characters.iter().position(|entry| entry.0 == character.0) {
                    let has_other_pov = characters
                        .iter()
                        .any(|(id, role)| *id != character.0 && *role == ParticipationRole::Pov);
                    if character.1 == ParticipationRole::Pov
                        && characters[index].1 != ParticipationRole::Pov
                        && !has_other_pov
                    {
                        characters[index].1 = ParticipationRole::Pov;
                    }
                } else {
                    let role = if character.1 == ParticipationRole::Pov
                        && characters
                            .iter()
                            .any(|(_, existing_role)| *existing_role == ParticipationRole::Pov)
                    {
                        // Keep the first POV when the author confirms a
                        // conflicting merge; retain later participants as
                        // ordinary characters rather than creating an
                        // invalid Scene with multiple POV characters.
                        ParticipationRole::Major
                    } else {
                        character.1
                    };
                    characters.push((character.0, role));
                }
            }
            for plot in self.scene_plotline_links(record.scene.id)? {
                if !plots
                    .iter()
                    .any(|existing: &ScenePlotline| existing.plotline_id == plot.plotline_id)
                {
                    plots.push(plot);
                }
            }
            for event in self.scene_event_links(record.scene.id)? {
                if !events
                    .iter()
                    .any(|existing: &(EventId, String)| existing.0 == event.0)
                {
                    events.push(event);
                }
            }
            for (definition, value) in self.scene_custom_field_values(record.scene.id)? {
                if let Some((_, current)) = custom
                    .iter_mut()
                    .find(|(candidate, _)| candidate.id == definition.id)
                {
                    if current.is_none() {
                        *current = value;
                    } else if let (
                        Some(FieldValue::EntityRefs(current)),
                        Some(FieldValue::EntityRefs(additional)),
                    ) = (current.as_mut(), value)
                    {
                        for target in additional {
                            if !current.contains(&target) {
                                current.push(target);
                            }
                        }
                    }
                } else {
                    custom.push((definition, value));
                }
            }
        }

        let mut merged_metadata = records[0].scene.clone();
        for record in records.iter().skip(1) {
            let other = &record.scene;
            if merged_metadata.synopsis.is_empty() && !other.synopsis.is_empty() {
                merged_metadata.synopsis.clone_from(&other.synopsis);
            }
            if merged_metadata.purpose.is_empty() && !other.purpose.is_empty() {
                merged_metadata.purpose.clone_from(&other.purpose);
            }
            if merged_metadata.goal.is_empty() && !other.goal.is_empty() {
                merged_metadata.goal.clone_from(&other.goal);
            }
            if merged_metadata.outcome.is_empty() && !other.outcome.is_empty() {
                merged_metadata.outcome.clone_from(&other.outcome);
            }
            if merged_metadata.start_time == story_core::StoryTime::unknown() {
                merged_metadata.start_time = other.start_time;
            }
            if merged_metadata.end_time == story_core::StoryTime::unknown() {
                merged_metadata.end_time = other.end_time;
            }
            if merged_metadata.pov_character.is_none() {
                merged_metadata.pov_character = other.pov_character;
            }
            if merged_metadata.start_location.is_none() {
                merged_metadata.start_location = other.start_location;
            }
            if merged_metadata.end_location.is_none() {
                merged_metadata.end_location = other.end_location;
            }
            if merged_metadata.language_code.is_none() {
                merged_metadata
                    .language_code
                    .clone_from(&other.language_code);
            }
            if merged_metadata.word_count_policy.is_none() {
                merged_metadata.word_count_policy = other.word_count_policy;
            }
        }
        if let Some((pov_character, _)) = characters
            .iter()
            .find(|(_, role)| *role == ParticipationRole::Pov)
        {
            merged_metadata.pov_character = Some(*pov_character);
        }
        let targets = records
            .iter()
            .map(|record| record.scene.target_words)
            .collect::<Vec<_>>();
        if targets.iter().any(Option::is_some) {
            merged_metadata.target_words =
                Some(targets.into_iter().flatten().try_fold(0u64, |sum, value| {
                    sum.checked_add(value).ok_or_else(|| {
                        AppError::Domain(
                            "combined planned word target exceeds the supported range".into(),
                        )
                    })
                })?);
        }

        let merged_hash = self.save_scene_text(primary, Some(&expected_hashes[0]), &merged_text)?;
        let update = (|| -> Result<()> {
            after_mutation("text")?;
            self.update_scene_metadata(&merged_metadata)?;
            after_mutation("metadata")?;
            self.set_scene_characters(primary, &characters)?;
            after_mutation("characters")?;
            self.set_scene_plotlines(primary, &plots, WordAttributionPolicy::EqualShare)?;
            after_mutation("plotlines")?;
            self.set_scene_event_links(primary, &events)?;
            after_mutation("events")?;
            for (definition, value) in custom {
                if let Some(value) = value {
                    self.set_custom_field_for_owner(
                        CustomFieldOwner::Scene(primary),
                        definition.id,
                        &value,
                    )?;
                }
            }
            after_mutation("custom metadata")?;
            let included = self.scene_is_included(primary)?;
            if records
                .iter()
                .skip(1)
                .any(|record| self.scene_is_included(record.scene.id).ok() != Some(included))
            {
                // Inclusion conflicts require the same explicit keep-first
                // confirmation as other scalar manuscript metadata.
                if !keep_first_conflicts {
                    return Err(AppError::Domain("publication inclusion differs between selected Scenes; confirm the first Scene's setting".into()));
                }
            }
            Ok(())
        })();
        if let Err(error) = update {
            let rollback = self.rollback_scene_merge(&[], &checkpoint);
            let rollback_detail = rollback
                .err()
                .map(|rollback| format!("; rollback also reported: {rollback}"))
                .unwrap_or_default();
            return Err(AppError::Domain(format!(
                "Scene merge did not complete; source Scenes remain recoverable and pre-merge snapshots were retained ({error}){rollback_detail}"
            )));
        }

        let mut archived = Vec::new();
        for record in records.iter().skip(1) {
            if let Err(error) = self.archive_scene(record.scene.id) {
                let rollback = self.rollback_scene_merge(&archived, &checkpoint);
                let rollback_detail = rollback
                    .err()
                    .map(|rollback| format!("; rollback also reported: {rollback}"))
                    .unwrap_or_default();
                return Err(AppError::Domain(format!(
                    "Scene merge stopped safely; selected source Scenes and snapshots remain recoverable ({error}){rollback_detail}"
                )));
            }
            archived.push(record.scene.id);
            if let Err(error) = after_mutation("archive") {
                let rollback = self.rollback_scene_merge(&archived, &checkpoint);
                let rollback_detail = rollback
                    .err()
                    .map(|rollback| format!("; rollback also reported: {rollback}"))
                    .unwrap_or_default();
                return Err(AppError::Domain(format!(
                    "Scene merge stopped safely; selected source Scenes and snapshots remain recoverable ({error}){rollback_detail}"
                )));
            }
        }
        let source_states = records
            .iter()
            .skip(1)
            .enumerate()
            .map(|(index, record)| {
                Ok(SceneMergeSceneState {
                    metadata: record.scene.clone(),
                    text: texts[index + 1].clone(),
                    chapter_id: record.chapter_id,
                    parent_scene_id: record.parent_scene_id,
                    position: record.position,
                    characters: self.scene_character_participation(record.scene.id)?,
                    plots: self.scene_plotline_links(record.scene.id)?,
                    events: self.scene_event_links(record.scene.id)?,
                    custom: self.scene_custom_field_values(record.scene.id)?,
                    included: self.scene_is_included(record.scene.id)?,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        self.last_scene_merge_undo = Some(SceneMergeUndoState {
            checkpoint,
            scene_ids: scenes.to_vec(),
            archived_sources: archived,
            source_states,
            merged_metadata: self.get_scene_metadata(primary)?,
            merged_characters: self.scene_character_participation(primary)?,
            merged_plots: self.scene_plotline_links(primary)?,
            merged_events: self.scene_event_links(primary)?,
            merged_custom: self.scene_custom_field_values(primary)?,
            included: self.scene_is_included(primary)?,
            applied: true,
        });
        let _ = merged_hash;
        Ok(primary)
    }

    fn rollback_scene_merge(
        &mut self,
        archived: &[SceneId],
        checkpoint: &SceneMergeCheckpoint,
    ) -> Result<()> {
        let mut errors = Vec::new();
        for id in archived.iter().rev() {
            if let Err(error) = self.restore_archived_scene(*id) {
                errors.push(format!("source restoration failed: {error}"));
            }
        }
        if let Err(error) = self.rollback_scene_merge_primary(checkpoint) {
            errors.push(format!("primary Scene rollback failed: {error}"));
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(AppError::Domain(errors.join("; ")))
        }
    }

    fn rollback_scene_merge_primary(&mut self, checkpoint: &SceneMergeCheckpoint) -> Result<()> {
        let (current_text, current_hash) = self.load_scene_text(checkpoint.primary)?;
        if current_text == checkpoint.merged_text {
            self.save_scene_text(
                checkpoint.primary,
                Some(&current_hash),
                &checkpoint.original_text,
            )?;
        } else {
            return Err(AppError::Domain(
                "the surviving Scene changed after merge; its text was kept for recovery".into(),
            ));
        }
        self.update_scene_metadata(&checkpoint.metadata)?;
        self.set_scene_characters(checkpoint.primary, &checkpoint.characters)?;
        self.set_scene_plotlines(
            checkpoint.primary,
            &checkpoint.plots,
            WordAttributionPolicy::EqualShare,
        )?;
        self.set_scene_event_links(checkpoint.primary, &checkpoint.events)?;

        let current_custom = self.scene_custom_field_values(checkpoint.primary)?;
        for (definition, value) in current_custom {
            if value.is_some()
                && !checkpoint
                    .custom
                    .iter()
                    .any(|(original, _)| original.id == definition.id)
            {
                self.clear_custom_field_for_owner(
                    CustomFieldOwner::Scene(checkpoint.primary),
                    definition.id,
                )?;
            }
        }
        for (definition, value) in &checkpoint.custom {
            match value {
                Some(value) => self.set_custom_field_for_owner(
                    CustomFieldOwner::Scene(checkpoint.primary),
                    definition.id,
                    value,
                )?,
                None => self.clear_custom_field_for_owner(
                    CustomFieldOwner::Scene(checkpoint.primary),
                    definition.id,
                )?,
            }
        }
        Ok(())
    }

    fn contiguous_scene_merge_records(&self, scenes: &[SceneId]) -> Result<Vec<SceneRecord>> {
        if scenes.len() < 2 {
            return Err(AppError::Domain(
                "select at least two adjacent Scenes to merge".into(),
            ));
        }
        let mut unique = std::collections::BTreeSet::new();
        if scenes.iter().any(|scene| !unique.insert(*scene)) {
            return Err(AppError::Domain(
                "a Scene can appear only once in a merge selection".into(),
            ));
        }
        let records = self.store.list_scenes(false)?;
        let mut selected = scenes
            .iter()
            .map(|scene| {
                records
                    .iter()
                    .find(|record| record.scene.id == *scene)
                    .cloned()
                    .ok_or_else(|| AppError::Domain("a selected Scene is no longer active".into()))
            })
            .collect::<Result<Vec<_>>>()?;
        let first = &selected[0];
        let first_position = first
            .position
            .ok_or_else(|| AppError::Domain("unplaced Scenes cannot be merged".into()))?;
        for (index, record) in selected.iter().enumerate() {
            if record.chapter_id != first.chapter_id
                || record.parent_scene_id != first.parent_scene_id
                || record.position != Some(first_position + index as u32)
            {
                return Err(AppError::Domain(
                    "select contiguous sibling Scenes in manuscript order".into(),
                ));
            }
        }
        selected.shrink_to_fit();
        Ok(selected)
    }
    pub fn create_unplaced_scene(&mut self, title: &str) -> Result<SceneId> {
        Ok(self.store.create_unplaced_scene(title)?)
    }
    pub fn create_scenes_batch(
        &mut self,
        placement: Option<(NodeId, u32)>,
        titles: &[String],
    ) -> Result<Vec<SceneId>> {
        Ok(self.store.create_scenes_batch(placement, titles)?)
    }
    pub fn create_scenes_batch_at_outline_parent(
        &mut self,
        placement: Option<(story_storage::OutlineParent, u32)>,
        titles: &[String],
    ) -> Result<Vec<SceneId>> {
        Ok(self
            .store
            .create_scenes_batch_at_outline_parent(placement, titles)?)
    }
    pub fn reorder_unplaced_scene(&mut self, scene: SceneId, position: u32) -> Result<()> {
        Ok(self.store.reorder_unplaced_scene(scene, position)?)
    }
    pub fn unplace_scene(&mut self, scene: SceneId, position: u32) -> Result<()> {
        Ok(self.store.unplace_scene(scene, position)?)
    }
    pub fn create_content_unit(
        &mut self,
        kind: ContentUnitKind,
        title: &str,
        parent: Option<NodeId>,
        position: u32,
        target_words: Option<u64>,
    ) -> Result<ContentUnitId> {
        Ok(self
            .store
            .create_content_unit(kind, title, parent, position, target_words)?)
    }
    pub fn move_content_unit(
        &mut self,
        id: ContentUnitId,
        parent: Option<NodeId>,
        position: u32,
    ) -> Result<()> {
        Ok(self.store.move_content_unit(id, parent, position)?)
    }
    pub fn duplicate_content_unit(&mut self, id: ContentUnitId) -> Result<ContentUnitId> {
        Ok(self.store.duplicate_content_unit(id)?)
    }
    pub fn get_content_unit(&self, id: ContentUnitId) -> Result<story_storage::ContentUnitRecord> {
        Ok(self.store.get_content_unit(id)?)
    }
    pub fn set_content_unit_language(
        &mut self,
        id: ContentUnitId,
        language_code: Option<&str>,
    ) -> Result<()> {
        Ok(self.store.set_content_unit_language(id, language_code)?)
    }
    pub fn list_content_units(
        &self,
        include_archived: bool,
    ) -> Result<Vec<story_storage::ContentUnitRecord>> {
        Ok(self.store.list_content_units(include_archived)?)
    }
    pub fn archive_content_unit(&mut self, id: ContentUnitId) -> Result<()> {
        Ok(self.store.archive_content_unit(id)?)
    }
    pub fn restore_archived_content_unit(&mut self, id: ContentUnitId) -> Result<()> {
        Ok(self.store.restore_archived_content_unit(id)?)
    }
    pub fn load_content_unit_text(&self, id: ContentUnitId) -> Result<(String, String)> {
        Ok(self.store.load_content_unit_text(id)?)
    }
    pub fn read_external_content_unit_text(&self, id: ContentUnitId) -> Result<(String, String)> {
        Ok(self.store.read_external_content_unit_text(id)?)
    }
    pub fn accept_external_content_unit_text(
        &mut self,
        id: ContentUnitId,
        expected_project_hash: &str,
        expected_external_hash: &str,
    ) -> Result<(String, String)> {
        Ok(self.store.accept_external_content_unit_text(
            id,
            expected_project_hash,
            expected_external_hash,
        )?)
    }
    pub fn save_content_unit_text(
        &mut self,
        id: ContentUnitId,
        expected: Option<&str>,
        text: &str,
    ) -> Result<String> {
        Ok(self.store.save_content_unit_text(id, expected, text)?)
    }
    pub fn content_unit_is_included(&self, id: ContentUnitId) -> Result<bool> {
        Ok(self.store.content_unit_is_included(id)?)
    }
    pub fn set_content_unit_included(&mut self, id: ContentUnitId, included: bool) -> Result<()> {
        Ok(self.store.set_content_unit_included(id, included)?)
    }
    pub fn set_manuscript_inclusions(
        &mut self,
        content_units: &[ContentUnitId],
        scenes: &[SceneId],
        included: bool,
    ) -> Result<()> {
        Ok(self
            .store
            .set_manuscript_inclusions(content_units, scenes, included)?)
    }
    pub fn rename_content_unit(&mut self, id: ContentUnitId, title: &str) -> Result<()> {
        Ok(self.store.rename_content_unit(id, title)?)
    }
    pub fn list_structural_nodes(&self) -> Result<Vec<story_storage::StructuralNodeSummary>> {
        Ok(self.store.list_structural_nodes()?)
    }

    /// Return the active prose documents in manuscript order for a structural
    /// node or the whole manuscript. This is metadata-only: it neither loads
    /// the source files nor filters documents excluded from publication. A
    /// continuous editor can therefore bind live shared buffers lazily and
    /// keep publication inclusion independent from authoring visibility.
    pub fn list_manuscript_documents(
        &self,
        root: Option<NodeId>,
    ) -> Result<Vec<ManuscriptDocumentReference>> {
        let nodes = self.list_structural_nodes()?;
        if root.is_some_and(|root| !nodes.iter().any(|node| node.id == root)) {
            return Err(AppError::Domain(
                "the selected manuscript container is no longer available".into(),
            ));
        }
        #[derive(Clone, Copy)]
        enum Child {
            Structural(NodeId),
            Scene(SceneId),
        }
        let documents = self.store.list_manuscript_text_document_summaries()?;
        let mut documents_by_parent = HashMap::<story_storage::OutlineParent, Vec<_>>::new();
        let mut scene_documents =
            HashMap::<SceneId, story_storage::ManuscriptTextDocumentSummary>::new();
        for document in documents {
            let parent = match (document.parent_node_id, document.parent_scene_id) {
                (Some(id), None) => story_storage::OutlineParent::Structural(id),
                (None, Some(id)) => story_storage::OutlineParent::Scene(id),
                (None, None) => story_storage::OutlineParent::Book,
                (Some(_), Some(_)) => {
                    return Err(AppError::Domain(
                        "manuscript document has multiple outline parents".into(),
                    ));
                }
            };
            if let story_storage::ManuscriptTextDocumentId::Scene(id) = document.id {
                scene_documents.insert(id, document.clone());
            }
            documents_by_parent
                .entry(parent)
                .or_default()
                .push(document);
        }

        let mut children =
            HashMap::<story_storage::OutlineParent, Vec<(u32, String, Child)>>::new();
        for node in &nodes {
            let parent = match (node.parent_id, node.parent_scene_id) {
                (Some(id), None) => story_storage::OutlineParent::Structural(id),
                (None, Some(id)) => story_storage::OutlineParent::Scene(id),
                (None, None) => story_storage::OutlineParent::Book,
                (Some(_), Some(_)) => {
                    return Err(AppError::Domain("outline item has multiple parents".into()));
                }
            };
            children.entry(parent).or_default().push((
                node.position,
                format!("node:{}", node.id),
                Child::Structural(node.id),
            ));
        }
        for (scene_id, document) in &scene_documents {
            let parent = match (document.parent_node_id, document.parent_scene_id) {
                (Some(id), None) => story_storage::OutlineParent::Structural(id),
                (None, Some(id)) => story_storage::OutlineParent::Scene(id),
                (None, None) => story_storage::OutlineParent::Book,
                (Some(_), Some(_)) => {
                    return Err(AppError::Domain(
                        "Scene has multiple outline parents".into(),
                    ));
                }
            };
            children.entry(parent).or_default().push((
                document.position,
                format!("scene:{scene_id}"),
                Child::Scene(*scene_id),
            ));
        }
        for siblings in children.values_mut() {
            siblings.sort_by(|left, right| (left.0, &left.1).cmp(&(right.0, &right.1)));
        }

        fn append_children(
            parent: story_storage::OutlineParent,
            nodes: &[story_storage::StructuralNodeSummary],
            children: &HashMap<story_storage::OutlineParent, Vec<(u32, String, Child)>>,
            documents_by_parent: &HashMap<
                story_storage::OutlineParent,
                Vec<story_storage::ManuscriptTextDocumentSummary>,
            >,
            scene_documents: &HashMap<SceneId, story_storage::ManuscriptTextDocumentSummary>,
            visited: &mut std::collections::HashSet<story_storage::OutlineParent>,
            output: &mut Vec<ManuscriptDocumentReference>,
        ) {
            if !visited.insert(parent) {
                return;
            }
            if let story_storage::OutlineParent::Structural(id) = parent
                && let Some(node) = nodes.iter().find(|node| node.id == id)
            {
                let mut own_prose = documents_by_parent
                    .get(&parent)
                    .into_iter()
                    .flatten()
                    .filter(|document| {
                        matches!(
                            document.id,
                            story_storage::ManuscriptTextDocumentId::ContentUnit(_)
                        )
                    })
                    .collect::<Vec<_>>();
                own_prose.sort_by_key(|document| (document.position, document.title.as_str()));
                if matches!(node.kind.as_str(), "section" | "chapter") {
                    output.extend(own_prose.into_iter().map(|document| {
                        ManuscriptDocumentReference {
                            identity: match document.id {
                                story_storage::ManuscriptTextDocumentId::ContentUnit(id) => {
                                    ManuscriptDocumentIdentity::ContentUnit(id)
                                }
                                story_storage::ManuscriptTextDocumentId::Scene(_) => unreachable!(),
                            },
                            title: document.title.clone(),
                        }
                    }));
                }
            }
            if let Some(sibling_rows) = children.get(&parent) {
                for (_, _, child) in sibling_rows {
                    match child {
                        Child::Structural(id) => append_children(
                            story_storage::OutlineParent::Structural(*id),
                            nodes,
                            children,
                            documents_by_parent,
                            scene_documents,
                            visited,
                            output,
                        ),
                        Child::Scene(id) => {
                            if !visited.insert(story_storage::OutlineParent::Scene(*id)) {
                                continue;
                            }
                            if let Some(document) = scene_documents.get(id) {
                                output.push(ManuscriptDocumentReference {
                                    identity: ManuscriptDocumentIdentity::Scene(*id),
                                    title: document.title.clone(),
                                });
                            }
                            visited.remove(&story_storage::OutlineParent::Scene(*id));
                            append_children(
                                story_storage::OutlineParent::Scene(*id),
                                nodes,
                                children,
                                documents_by_parent,
                                scene_documents,
                                visited,
                                output,
                            );
                        }
                    }
                }
            }
        }

        let mut output = Vec::new();
        let mut visited = std::collections::HashSet::new();
        let parent = root.map_or(
            story_storage::OutlineParent::Book,
            story_storage::OutlineParent::Structural,
        );
        append_children(
            parent,
            &nodes,
            &children,
            &documents_by_parent,
            &scene_documents,
            &mut visited,
            &mut output,
        );
        Ok(output)
    }
    pub fn rename_structural_node(&mut self, id: NodeId, title: &str) -> Result<()> {
        Ok(self.store.rename_structural_node(id, title)?)
    }
    pub fn update_structural_node_synopsis(&mut self, id: NodeId, synopsis: &str) -> Result<()> {
        Ok(self.store.update_structural_node_synopsis(id, synopsis)?)
    }
    pub fn update_structural_node_target_words(
        &mut self,
        id: NodeId,
        target_words: Option<u64>,
    ) -> Result<()> {
        Ok(self
            .store
            .update_structural_node_target_words(id, target_words)?)
    }
    pub fn word_budget_allocation(&self, owner: WordBudgetOwner) -> Result<WordBudgetAllocation> {
        Ok(self.store.word_budget_allocation(owner)?)
    }
    pub fn set_word_budget_target(
        &mut self,
        owner: WordBudgetOwner,
        target_words: Option<u64>,
    ) -> Result<Vec<WordBudgetSummary>> {
        Ok(self.store.set_word_budget_target(owner, target_words)?)
    }
    pub fn recalculate_word_budgets(&mut self) -> Result<Vec<WordBudgetSummary>> {
        Ok(self.store.recalculate_word_budgets()?)
    }
    pub fn convert_structural_node(&mut self, id: NodeId, kind: NodeKind) -> Result<()> {
        Ok(self.store.convert_structural_node(id, kind)?)
    }
    pub fn undo_structural_conversion(&mut self, id: uuid::Uuid) -> Result<NodeId> {
        Ok(self.store.undo_structural_conversion(id)?)
    }
    pub fn redo_structural_conversion(&mut self, id: uuid::Uuid) -> Result<NodeId> {
        Ok(self.store.redo_structural_conversion(id)?)
    }
    pub fn latest_structural_conversion(
        &self,
        undone: bool,
    ) -> Result<Option<(uuid::Uuid, NodeId)>> {
        Ok(self.store.latest_structural_conversion(undone)?)
    }
    pub fn convert_structural_node_to_scene(&mut self, id: NodeId) -> Result<()> {
        Ok(self.store.convert_structural_node_to_scene(id)?)
    }
    pub fn convert_scene_to_structural_node(&mut self, id: SceneId, kind: NodeKind) -> Result<()> {
        Ok(self.store.convert_scene_to_structural_node(id, kind)?)
    }
    pub fn list_archived_structural_nodes(
        &self,
    ) -> Result<Vec<story_storage::StructuralNodeSummary>> {
        Ok(self.store.list_archived_structural_nodes()?)
    }
    pub fn next_structural_node_position(&self, parent: Option<NodeId>) -> Result<u32> {
        Ok(self.store.next_structural_node_position(parent)?)
    }
    pub fn next_outline_item_position(&self, parent: story_storage::OutlineParent) -> Result<u32> {
        Ok(self.store.next_outline_item_position(parent)?)
    }
    /// Capture the current document structure as a reusable, declarative
    /// template. Canonical prose, project identity, attachments, research and
    /// other project-specific facts are deliberately excluded.
    pub fn project_template_from_current(&self, id: &str, name: &str) -> Result<ProjectTemplate> {
        let project = self.get_project()?;
        let structural_nodes = self.list_structural_nodes()?;
        let node_keys = structural_nodes
            .iter()
            .enumerate()
            .map(|(index, node)| (node.id, format!("node-{:04}", index + 1)))
            .collect::<std::collections::BTreeMap<_, _>>();
        let field_definitions = self.store.list_custom_field_definitions()?;
        if let Some(field) = field_definitions.iter().find(|field| {
            matches!(
                field.field_type,
                FieldType::EntityRef | FieldType::EntityRefs
            ) && field.default_value.is_some()
        }) {
            return Err(AppError::Domain(format!(
                "cannot save template: entity-reference field {:?} has a project-specific default",
                field.name
            )));
        }
        let mut template = ProjectTemplate {
            schema_version: 1,
            template_revision: 1,
            id: id.into(),
            name: name.into(),
            book_type: project.book_type,
            target_words: project.target_words,
            nodes: Vec::new(),
            content_units: Vec::new(),
            scenes: Vec::new(),
            custom_fields: field_definitions
                .into_iter()
                .enumerate()
                .map(|(index, field)| ProjectTemplateCustomField {
                    key: format!("field-{:04}", index + 1),
                    name: field.name,
                    field_type: field.field_type,
                    required: field.required,
                    default_value: if matches!(
                        field.field_type,
                        FieldType::EntityRef | FieldType::EntityRefs
                    ) {
                        None
                    } else {
                        field.default_value
                    },
                    enum_values: field.enum_values,
                    reference_kind: field.reference_kind,
                })
                .collect(),
        };
        for (index, node) in structural_nodes.iter().enumerate() {
            let kind = match node.kind.as_str() {
                "section" => NodeKind::Section,
                "chapter" => NodeKind::Chapter,
                "group" => NodeKind::Group,
                _ => {
                    return Err(AppError::Domain(format!(
                        "cannot template unsupported structural node kind {}",
                        node.kind
                    )));
                }
            };
            let parent_key = node
                .parent_id
                .map(|parent| {
                    node_keys.get(&parent).cloned().ok_or_else(|| {
                        AppError::Domain(format!(
                            "structural node {} has a missing template parent",
                            node.id
                        ))
                    })
                })
                .transpose()?;
            template.nodes.push(ProjectTemplateNode {
                key: node_keys[&node.id].clone(),
                parent_key,
                kind,
                title: node.title.clone(),
                position: node.position,
            });
            debug_assert_eq!(index + 1, template.nodes.len());
        }
        let content_keys = self
            .list_content_units(false)?
            .into_iter()
            .enumerate()
            .map(|(index, unit)| (unit, format!("content-{:04}", index + 1)))
            .collect::<Vec<_>>();
        for (unit, key) in content_keys {
            let parent_key = unit
                .parent_id
                .map(|parent| {
                    node_keys.get(&parent).cloned().ok_or_else(|| {
                        AppError::Domain(format!(
                            "content unit {} has a missing template parent",
                            unit.id
                        ))
                    })
                })
                .transpose()?;
            template.content_units.push(ProjectTemplateContentUnit {
                key,
                parent_key,
                kind: unit.kind,
                title: unit.title,
                position: unit.position,
                target_words: unit.target_words,
            });
        }
        for (index, scene) in self.list_scenes(false)?.into_iter().enumerate() {
            let chapter_id = scene.chapter_id.ok_or_else(|| {
                AppError::Domain(format!(
                    "cannot save template: active scene {} has no chapter placement",
                    scene.scene.id
                ))
            })?;
            let chapter_key = node_keys.get(&chapter_id).ok_or_else(|| {
                AppError::Domain(format!(
                    "cannot save template: scene {} refers to a missing chapter",
                    scene.scene.id
                ))
            })?;
            if !structural_nodes.iter().any(|node| node.id == chapter_id) {
                return Err(AppError::Domain(format!(
                    "cannot save template: scene {} is placed outside the structural outline",
                    scene.scene.id
                )));
            }
            template.scenes.push(ProjectTemplateScene {
                key: format!("scene-{:04}", index + 1),
                chapter_key: chapter_key.clone(),
                title: scene.scene.title,
                position: scene.position.ok_or_else(|| {
                    AppError::Domain(format!(
                        "cannot save template: scene {} has no manuscript position",
                        scene.scene.id
                    ))
                })?,
                target_words: scene.scene.target_words,
            });
        }
        template.validate().map_err(AppError::Domain)?;
        Ok(template)
    }
    pub fn get_scene(&self, id: SceneId) -> Result<SceneRecord> {
        Ok(self.store.get_scene(id)?)
    }
    pub fn list_scenes(&self, include_archived: bool) -> Result<Vec<SceneRecord>> {
        Ok(self.store.list_scenes(include_archived)?)
    }
    pub fn list_scene_placements(
        &self,
        include_archived: bool,
    ) -> Result<Vec<(SceneId, Option<NodeId>)>> {
        Ok(self.store.list_scene_placements(include_archived)?)
    }
    pub fn list_unplaced_scene_ids(&self, include_archived: bool) -> Result<Vec<SceneId>> {
        Ok(self.store.list_unplaced_scene_ids(include_archived)?)
    }
    pub fn list_scene_placement_summaries(
        &self,
        include_archived: bool,
    ) -> Result<Vec<story_storage::ScenePlacementSummary>> {
        Ok(self
            .store
            .list_scene_placement_summaries(include_archived)?)
    }
    pub fn list_scene_synopses(&self, include_archived: bool) -> Result<Vec<(SceneId, String)>> {
        Ok(self.store.list_scene_synopses(include_archived)?)
    }
    pub fn list_scene_outliner_sort_metadata(
        &self,
    ) -> Result<Vec<story_storage::SceneOutlinerSortMetadata>> {
        Ok(self.store.list_scene_outliner_sort_metadata()?)
    }
    pub fn list_manuscript_statuses(&self) -> Result<Vec<story_core::ManuscriptStatusDefinition>> {
        Ok(self.store.list_manuscript_statuses()?)
    }
    pub fn update_manuscript_statuses(
        &mut self,
        definitions: &[story_core::ManuscriptStatusDefinition],
    ) -> Result<()> {
        Ok(self.store.update_manuscript_statuses(definitions)?)
    }
    pub fn scene_is_included(&self, id: SceneId) -> Result<bool> {
        Ok(self.store.scene_is_included(id)?)
    }
    pub fn set_scene_included(&mut self, id: SceneId, included: bool) -> Result<()> {
        Ok(self.store.set_scene_included(id, included)?)
    }
    pub fn set_scene_inclusions(&mut self, ids: &[SceneId], included: bool) -> Result<()> {
        Ok(self.store.set_scene_inclusions(ids, included)?)
    }
    pub fn list_excluded_scene_ids(&self) -> Result<Vec<SceneId>> {
        Ok(self.store.list_excluded_scene_ids()?)
    }
    pub fn list_project_symbols(&self) -> Result<Vec<ProjectSymbolDefinition>> {
        let mut symbols = Vec::new();
        for scene in self.list_scenes(false)? {
            symbols.push(ProjectSymbolDefinition {
                entity_kind: "scene".into(),
                entity_id: scene.scene.id.to_string(),
                name: scene.scene.title,
                aliases: Vec::new(),
                source_path: Some(self.store.scene_content_relative_path(scene.scene.id)?),
            });
        }
        for node in self
            .list_structural_nodes()?
            .into_iter()
            .filter(|node| node.kind == "chapter")
        {
            symbols.push(ProjectSymbolDefinition {
                entity_kind: "chapter".into(),
                entity_id: node.id.to_string(),
                name: node.title,
                aliases: Vec::new(),
                source_path: None,
            });
        }
        for character in self.list_characters()? {
            let record = self.get_character(character.id)?;
            let aliases = std::iter::once(record.full_name)
                .chain(std::iter::once(record.preferred_name))
                .chain(record.aliases)
                .filter(|alias| !alias.is_empty())
                .collect::<Vec<_>>();
            symbols.push(ProjectSymbolDefinition {
                entity_kind: "character".into(),
                entity_id: character.id.to_string(),
                name: character.name,
                aliases,
                source_path: None,
            });
        }
        for location in self.list_locations()? {
            symbols.push(ProjectSymbolDefinition {
                entity_kind: "location".into(),
                entity_id: location.id.to_string(),
                name: location.name,
                aliases: Vec::new(),
                source_path: None,
            });
        }
        for object in self.list_story_objects()? {
            symbols.push(ProjectSymbolDefinition {
                entity_kind: "object".into(),
                entity_id: object.id.to_string(),
                name: object.name,
                aliases: Vec::new(),
                source_path: None,
            });
        }
        for plotline in self.list_plotlines()? {
            symbols.push(ProjectSymbolDefinition {
                entity_kind: "plotline".into(),
                entity_id: plotline.id.to_string(),
                name: plotline.name,
                aliases: Vec::new(),
                source_path: None,
            });
        }
        for event in self.list_events()? {
            symbols.push(ProjectSymbolDefinition {
                entity_kind: "event".into(),
                entity_id: event.id.to_string(),
                name: event.title,
                aliases: Vec::new(),
                source_path: None,
            });
        }
        for research in self.list_research_items()? {
            symbols.push(ProjectSymbolDefinition {
                entity_kind: "research".into(),
                entity_id: research.id.to_string(),
                name: research.title,
                aliases: Vec::new(),
                source_path: None,
            });
        }
        symbols.sort_by(|left, right| {
            left.name
                .to_lowercase()
                .cmp(&right.name.to_lowercase())
                .then_with(|| left.entity_kind.cmp(&right.entity_kind))
                .then_with(|| left.entity_id.cmp(&right.entity_id))
        });
        Ok(symbols)
    }

    pub fn build_emacs_tags_export(&self) -> Result<EmacsTagsExport> {
        let symbols = self.list_project_symbols()?;
        let mut markdown = String::from(
            "# Generated Writer's IDE symbol index\n\nGenerated from stable project entity IDs. Re-export after project changes.\n",
        );
        let mut entries = Vec::new();
        for symbol in symbols {
            let clean = |value: &str| {
                value
                    .chars()
                    .map(|character| {
                        if character.is_control() {
                            ' '
                        } else {
                            character
                        }
                    })
                    .collect::<String>()
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
            };
            let name = clean(&symbol.name);
            if name.is_empty() {
                continue;
            }
            let heading = format!(
                "## {}: {} [{}]",
                clean(&symbol.entity_kind),
                name,
                clean(&symbol.entity_id)
            );
            let offset = markdown.len();
            let line = markdown.bytes().filter(|byte| *byte == b'\n').count() + 1;
            markdown.push_str(&heading);
            markdown.push('\n');
            markdown.push_str("Entity ID: `");
            markdown.push_str(&clean(&symbol.entity_id));
            markdown.push_str("`\n");
            let aliases = symbol
                .aliases
                .iter()
                .map(|alias| clean(alias))
                .filter(|alias| !alias.is_empty())
                .collect::<Vec<_>>();
            if !aliases.is_empty() {
                markdown.push_str("Aliases: ");
                markdown.push_str(
                    &aliases
                        .iter()
                        .map(|alias| format!("`{alias}`"))
                        .collect::<Vec<_>>()
                        .join(", "),
                );
                markdown.push('\n');
            }
            if let Some(path) = symbol.source_path {
                markdown.push_str("Project source: `");
                markdown.push_str(&clean(&path.to_string_lossy()));
                markdown.push_str("`\n");
            } else {
                markdown.push_str("Definition: structured project record\n");
            }
            let mut tag_names = vec![name];
            tag_names.extend(aliases);
            tag_names.sort();
            tag_names.dedup();
            for tag_name in tag_names
                .into_iter()
                .filter(|tag_name| !tag_name.is_empty())
            {
                entries.push((heading.clone(), tag_name, line, offset));
            }
        }
        let mut tags_file = format!("\u{c}\nsymbols.md,{}\n", markdown.len());
        for (text, name, line, offset) in entries {
            tags_file.push_str(&text);
            tags_file.push('\u{7f}');
            tags_file.push_str(&name);
            tags_file.push('\u{1}');
            tags_file.push_str(&format!("{line},{offset}\n"));
        }
        Ok(EmacsTagsExport {
            symbols_markdown: markdown,
            tags_file,
        })
    }

    pub fn export_emacs_tags(&self) -> Result<PathBuf> {
        let root = self
            .project_root()
            .canonicalize()
            .map_err(|error| AppError::Domain(format!("open project for TAGS export: {error}")))?;
        let control = root.join(".writers-ide");
        fs::create_dir_all(&control).map_err(|error| {
            AppError::Domain(format!("create symbol export directory: {error}"))
        })?;
        let metadata = fs::symlink_metadata(&control).map_err(|error| {
            AppError::Domain(format!("inspect symbol export directory: {error}"))
        })?;
        if metadata.file_type().is_symlink() || !metadata.is_dir() {
            return Err(AppError::Domain(
                "symbol export directory must be a real project directory".into(),
            ));
        }
        let directory = control.join("tags");
        fs::create_dir_all(&directory)
            .map_err(|error| AppError::Domain(format!("create TAGS directory: {error}")))?;
        let metadata = fs::symlink_metadata(&directory)
            .map_err(|error| AppError::Domain(format!("inspect TAGS directory: {error}")))?;
        if metadata.file_type().is_symlink() || !metadata.is_dir() {
            return Err(AppError::Domain(
                "symbol TAGS directory must be a real project directory".into(),
            ));
        }
        let directory = directory
            .canonicalize()
            .map_err(|error| AppError::Domain(format!("resolve TAGS directory: {error}")))?;
        if !directory.starts_with(&root) {
            return Err(AppError::Domain(
                "symbol export path escapes the project".into(),
            ));
        }
        let export = self.build_emacs_tags_export()?;
        write_project_file_atomically(
            &directory.join("symbols.md"),
            export.symbols_markdown.as_bytes(),
        )?;
        write_project_file_atomically(&directory.join("TAGS"), export.tags_file.as_bytes())?;
        Ok(directory.join("TAGS"))
    }
    pub fn analytics_dataset(&self) -> Result<Vec<story_analysis::SceneAnalysisInput>> {
        let mut result = Vec::new();
        let all_scenes = self.store.list_scenes(false)?;
        let scene_parents = all_scenes
            .iter()
            .map(|row| (row.scene.id, (row.chapter_id, row.parent_scene_id)))
            .collect::<std::collections::HashMap<_, _>>();
        let structural_nodes = self.store.list_structural_nodes()?;
        let structural_parents = structural_nodes
            .iter()
            .map(|node| (node.id, node.parent_id))
            .collect::<std::collections::HashMap<_, _>>();
        let locations = self
            .store
            .list_locations()?
            .into_iter()
            .map(|item| (item.id.to_string(), item.name))
            .collect::<std::collections::HashMap<_, _>>();
        let events = self
            .store
            .list_events()?
            .into_iter()
            .map(|item| (item.id.to_string(), item.title))
            .collect::<std::collections::HashMap<_, _>>();
        for row in all_scenes {
            let mut structural_path = Vec::new();
            let mut visited_nodes = std::collections::HashSet::new();
            let mut structural_id = row.chapter_id;
            let mut parent_scene_id = row.parent_scene_id;
            while structural_id.is_none()
                && let Some(parent_scene) = parent_scene_id
            {
                if let Some((parent_structure, next_parent_scene)) =
                    scene_parents.get(&parent_scene)
                {
                    structural_id = *parent_structure;
                    parent_scene_id = *next_parent_scene;
                } else {
                    break;
                }
            }
            while let Some(node_id) = structural_id {
                if !visited_nodes.insert(node_id) {
                    break;
                }
                structural_path.push(node_id.to_string());
                structural_id = structural_parents.get(&node_id).copied().flatten();
            }
            structural_path.reverse();
            let characters = self
                .store
                .scene_character_analytics(row.scene.id)?
                .into_iter()
                .map(|(id, name, role)| {
                    let role = match role.as_str() {
                        "pov" => ParticipationRole::Pov,
                        "major" => ParticipationRole::Major,
                        "minor" => ParticipationRole::Minor,
                        "off_camera" => ParticipationRole::OffCamera,
                        _ => ParticipationRole::Mentioned,
                    };
                    story_analysis::CharacterOnScene { id, name, role }
                })
                .collect();
            let plotlines = self
                .store
                .scene_plotline_analytics(row.scene.id)?
                .into_iter()
                .map(|(id, name)| story_analysis::PlotlineOnScene { id, name })
                .collect();
            let mut location_ids = std::collections::BTreeSet::new();
            location_ids.extend(row.scene.start_location.map(|id| id.to_string()));
            location_ids.extend(row.scene.end_location.map(|id| id.to_string()));
            let locations = location_ids
                .into_iter()
                .map(|id| story_analysis::StoryEntityOnScene {
                    name: locations.get(&id).cloned().unwrap_or_else(|| id.clone()),
                    id,
                })
                .collect();
            let events = self
                .store
                .scene_event_links(row.scene.id)?
                .into_iter()
                .map(|(id, _kind)| id.to_string())
                .collect::<std::collections::BTreeSet<_>>()
                .into_iter()
                .map(|id| story_analysis::StoryEntityOnScene {
                    name: events.get(&id).cloned().unwrap_or_else(|| id.clone()),
                    id,
                })
                .collect();
            let (start_boundary, end_boundary) =
                self.store.scene_interval_boundaries(row.scene.id)?;
            result.push(story_analysis::SceneAnalysisInput {
                scene_id: row.scene.id.to_string(),
                title: row.scene.title,
                chapter_id: row.chapter_id.map(|id| id.to_string()),
                structural_path,
                actual_words: row.actual_words,
                target_words: row.scene.target_words,
                start_time: row.scene.start_time,
                end_time: row.scene.end_time,
                start_boundary,
                end_boundary,
                characters,
                plotlines,
                locations,
                events,
            });
        }
        Ok(result)
    }
    /// Return the manuscript scene identities used by a managed publication
    /// profile. This follows the same two inclusion sources as compilation:
    /// explicit assembly membership when configured, otherwise the canonical
    /// per-scene publication inclusion flags.
    pub fn analytics_scene_ids_for_publication_profile(
        &self,
        profile_name: &str,
    ) -> Result<std::collections::BTreeSet<String>> {
        let recipe = self.get_compile_configuration(profile_name)?;
        if let Some(assembly_id) = recipe.assembly_id.as_deref() {
            let assembly = AssemblyId(uuid::Uuid::parse_str(assembly_id).map_err(|error| {
                AppError::Domain(format!(
                    "publication profile has an invalid assembly UUID: {error}"
                ))
            })?);
            let assemblies = self.store.list_assemblies()?;
            if !assemblies.iter().any(|item| item.id == assembly) {
                return Err(AppError::Domain(format!(
                    "publication profile '{}' refers to a missing manuscript assembly",
                    recipe.name
                )));
            }
            Ok(self
                .store
                .list_assembly_items(assembly)?
                .into_iter()
                .filter(|item| item.included)
                .filter_map(|item| item.scene_id)
                .map(|scene| scene.to_string())
                .collect())
        } else {
            let mut selected = std::collections::BTreeSet::new();
            for row in self.store.list_scenes(false)? {
                if self.store.scene_is_included(row.scene.id)? {
                    selected.insert(row.scene.id.to_string());
                }
            }
            Ok(selected)
        }
    }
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

    fn render_artifact_recording_failure<F>(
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

    fn persist_compile_run_record(&self, record: &CompileRunRecord) -> Result<String> {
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
    pub fn compile_diagnostics(&self) -> Result<Vec<story_document::CompileDiagnostic>> {
        match self.compile_diagnostics_with_policy(&story_document::DiagnosticPolicy::default()) {
            Ok(diagnostics) => Ok(diagnostics),
            Err(AppError::Storage(StorageError::Conflict(_))) => {
                // Compilation still refuses an unresolved external edit. The
                // diagnostic workflow can safely inspect the external bytes
                // without adopting them, so authors can find Unicode issues
                // before choosing which version to retain.
                let external = self.store.list_external_manuscript_text_versions()?;
                let mut diagnostics = Vec::new();
                for document in external {
                    diagnostics.push(story_document::CompileDiagnostic {
                        code: "external-manuscript-change".into(),
                        category: "external-change".into(),
                        severity: story_document::DiagnosticSeverity::Warning,
                        effective_level: None,
                        message: format!(
                            "External changes need review in '{}'",
                            document.title
                        ),
                        remediation_hint: Some(
                            "Review and resolve the external manuscript version before compiling; Unicode findings below inspect it without changing either version".into(),
                        ),
                        source_entity_id: Some(document.document_id.clone()),
                        source_range: None,
                        generated_file: None,
                        generated_line: None,
                        suppressed_by: None,
                        suppressed: false,
                    });
                    let language = document.language_code.as_deref().unwrap_or("en-GB");
                    for finding in
                        story_core::unicode_hygiene::inspect(&document.text, Some(language))
                    {
                        diagnostics.push(story_document::CompileDiagnostic {
                            code: format!(
                                "external-unicode-{}",
                                finding
                                    .code_point
                                    .to_ascii_lowercase()
                                    .replace("u+", "u")
                                    .replace(' ', "-")
                            ),
                            category: "unicode-hygiene".into(),
                            severity: match finding.action {
                                story_core::unicode_hygiene::HygieneAction::Review
                                | story_core::unicode_hygiene::HygieneAction::Inspect => {
                                    story_document::DiagnosticSeverity::Information
                                }
                                _ => story_document::DiagnosticSeverity::Warning,
                            },
                            effective_level: None,
                            message: format!(
                                "{} in externally changed '{}' at line {}, column {}",
                                finding.code_point,
                                document.title,
                                finding.line,
                                finding.column
                            ),
                            remediation_hint: Some(
                                "Inspect the external version and choose how to resolve the save conflict; WIDE has not normalised it".into(),
                            ),
                            source_entity_id: Some(document.document_id.clone()),
                            source_range: Some(story_document::SourceRange {
                                start: finding.byte_range.start,
                                end: finding.byte_range.end,
                            }),
                            generated_file: None,
                            generated_line: None,
                            suppressed_by: None,
                            suppressed: false,
                        });
                    }
                }
                if diagnostics.is_empty() {
                    return Err(AppError::Storage(StorageError::Conflict(
                        "external manuscript modification could not be read for inspection".into(),
                    )));
                }
                Ok(diagnostics)
            }
            Err(error) => Err(error),
        }
    }

    pub fn add_diagnostic_suppression(
        &mut self,
        diagnostic: &story_document::CompileDiagnostic,
        scope: &str,
        reason: &str,
        expires_unix_ms: Option<i64>,
    ) -> Result<String> {
        if matches!(diagnostic.category.as_str(), "renderer" | "operational")
            || (diagnostic.severity == story_document::DiagnosticSeverity::Error
                && diagnostic.category == "renderer")
        {
            return Err(AppError::Domain(
                "operational and renderer diagnostics cannot be suppressed".into(),
            ));
        }
        let (scene_id, finding_fingerprint) = match scope {
            "rule" => (None, None),
            "scene" => (
                Some(diagnostic.source_entity_id.clone().ok_or_else(|| {
                    AppError::Domain("scene suppression requires a source entity".into())
                })?),
                None,
            ),
            "finding" => (
                Some(diagnostic.source_entity_id.clone().ok_or_else(|| {
                    AppError::Domain("finding suppression requires a source entity".into())
                })?),
                Some(diagnostic.finding_fingerprint()),
            ),
            _ => {
                return Err(AppError::Domain(
                    "suppression scope must be rule, scene, or finding".into(),
                ));
            }
        };
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis()
            .min(i64::MAX as u128) as i64;
        if reason.trim().is_empty() || expires_unix_ms.is_some_and(|expiry| expiry <= now) {
            return Err(AppError::Domain(
                "suppression requires a reason and any expiry must be in the future".into(),
            ));
        }
        let id = uuid::Uuid::new_v4().to_string();
        let record = DiagnosticSuppressionRecord {
            id: id.clone(),
            rule_id: diagnostic.code.clone(),
            scope: scope.to_owned(),
            scene_id,
            finding_fingerprint,
            reason: reason.trim().to_owned(),
            created_unix_ms: now,
            expires_unix_ms,
            triggering_fingerprint: self.compile_source_fingerprint().ok(),
            status: "active".into(),
            last_checked_unix_ms: now,
        };
        self.store.create_diagnostic_suppression(&record)?;
        Ok(id)
    }

    pub fn diagnostic_suppressions(&self) -> Result<Vec<DiagnosticSuppressionRecord>> {
        self.store
            .list_diagnostic_suppressions()
            .map_err(Into::into)
    }

    pub fn revoke_diagnostic_suppression(&self, id: &str) -> Result<()> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis()
            .min(i64::MAX as u128) as i64;
        self.store
            .update_diagnostic_suppression_state(id, "revoked", now)
            .map_err(Into::into)
    }

    fn compile_diagnostics_with_policy(
        &self,
        policy: &story_document::DiagnosticPolicy,
    ) -> Result<Vec<story_document::CompileDiagnostic>> {
        let input = self.processing_input()?;
        let ir = story_pipeline::compile_ir(&input);
        self.compile_diagnostics_for_ir(&ir, policy)
    }

    fn compile_diagnostics_for_ir(
        &self,
        ir: &story_document::CompileIr,
        policy: &story_document::DiagnosticPolicy,
    ) -> Result<Vec<story_document::CompileDiagnostic>> {
        let mut diagnostics = story_document::deterministic_diagnostics(ir, policy);
        let included_scene_ids = ir
            .units
            .iter()
            .filter(|unit| unit.kind == story_document::ContentUnitKind::Scene)
            .map(|unit| unit.id.as_str())
            .collect::<std::collections::BTreeSet<_>>();
        let known_scene_ids = self
            .list_scenes(false)?
            .into_iter()
            .map(|record| record.scene.id.to_string())
            .collect::<std::collections::BTreeSet<_>>();
        for entry in &ir.index_entries {
            if included_scene_ids.contains(entry.scene_id.as_str()) {
                continue;
            }
            let known = known_scene_ids.contains(entry.scene_id.as_str());
            let (message, remediation_hint) = if known {
                (
                    format!(
                        "subject index entry ‘{}’ is omitted because its Scene is not in this publication",
                        entry.term
                    ),
                    "Include the Scene in this publication or move the index mark to an included Scene".into(),
                )
            } else {
                (
                    format!(
                        "subject index entry ‘{}’ refers to a Scene that no longer exists",
                        entry.term
                    ),
                    "Remove the stale index entry or recreate it on an existing Scene".into(),
                )
            };
            diagnostics.push(story_document::CompileDiagnostic {
                code: "index-entry-source-unavailable".into(),
                category: "publication".into(),
                severity: story_document::DiagnosticSeverity::Warning,
                effective_level: None,
                message,
                remediation_hint: Some(remediation_hint),
                source_entity_id: Some(entry.scene_id.clone()),
                source_range: None,
                generated_file: None,
                generated_line: None,
                suppressed_by: None,
                suppressed: false,
            });
        }
        let project_language = ir.language_code.as_deref().unwrap_or("en-GB");
        for unit in &ir.units {
            let language = unit.language_code.as_deref().unwrap_or(project_language);
            for segment in &unit.segments {
                let source = &segment.document.source;
                let mut findings = story_core::unicode_hygiene::inspect(source, Some(language));
                findings.retain(|finding| {
                    let Some(span) = segment.language_spans.iter().find(|span| {
                        usize::try_from(span.start_byte).ok().is_some_and(|start| {
                            start <= finding.byte_range.start
                                && usize::try_from(span.end_byte)
                                    .ok()
                                    .is_some_and(|end| finding.byte_range.end <= end)
                        })
                    }) else {
                        return true;
                    };
                    if span.language_code == language {
                        return true;
                    }
                    let Some(start) = usize::try_from(span.start_byte).ok() else {
                        return true;
                    };
                    let Some(end) = usize::try_from(span.end_byte).ok() else {
                        return true;
                    };
                    if end > source.len()
                        || !source.is_char_boundary(start)
                        || !source.is_char_boundary(end)
                    {
                        return true;
                    }
                    let local_range =
                        (finding.byte_range.start - start)..(finding.byte_range.end - start);
                    story_core::unicode_hygiene::inspect(
                        &source[start..end],
                        Some(&span.language_code),
                    )
                    .iter()
                    .any(|localized| localized.byte_range == local_range)
                });
                let mut counts = std::collections::BTreeMap::<String, usize>::new();
                for finding in &findings {
                    *counts.entry(finding.code_point.clone()).or_default() += 1;
                }
                let mut seen = std::collections::BTreeMap::<String, usize>::new();
                for finding in findings {
                    *seen.entry(finding.code_point.clone()).or_default() += 1;
                    let code = format!(
                        "unicode-{}",
                        finding
                            .code_point
                            .to_ascii_lowercase()
                            .replace("u+", "u")
                            .replace(' ', "-")
                    );
                    let severity = match finding.action {
                        story_core::unicode_hygiene::HygieneAction::Review
                        | story_core::unicode_hygiene::HygieneAction::Inspect => {
                            story_document::DiagnosticSeverity::Information
                        }
                        story_core::unicode_hygiene::HygieneAction::NormalizeLineEnding
                        | story_core::unicode_hygiene::HygieneAction::ReplaceWithSpace
                        | story_core::unicode_hygiene::HygieneAction::Remove => {
                            story_document::DiagnosticSeverity::Warning
                        }
                    };
                    let remediation_hint = match finding.action {
                        story_core::unicode_hygiene::HygieneAction::NormalizeLineEnding => {
                            "Review the line ending; publication output uses the canonical text stream"
                        }
                        story_core::unicode_hygiene::HygieneAction::ReplaceWithSpace => {
                            "Preview an explicit replacement with an ordinary space"
                        }
                        story_core::unicode_hygiene::HygieneAction::Remove => {
                            "Preview removal only if this character is unintended"
                        }
                        story_core::unicode_hygiene::HygieneAction::Review
                        | story_core::unicode_hygiene::HygieneAction::Inspect => {
                            "Review the character in context; it may be intentional"
                        }
                    };
                    diagnostics.push(story_document::CompileDiagnostic {
                        code,
                        category: "unicode-hygiene".into(),
                        severity,
                        effective_level: None,
                        message: format!(
                            "{} in '{}' at line {}, column {} (occurrence {} of {})",
                            finding.code_point,
                            unit.title,
                            finding.line,
                            finding.column,
                            seen[&finding.code_point],
                            counts[&finding.code_point]
                        ),
                        remediation_hint: Some(remediation_hint.into()),
                        source_entity_id: Some(segment.source_entity_id.clone()),
                        source_range: Some(story_document::SourceRange {
                            start: finding.byte_range.start,
                            end: finding.byte_range.end,
                        }),
                        generated_file: None,
                        generated_line: None,
                        suppressed_by: None,
                        suppressed: false,
                    });
                }
            }
        }
        let proofreading = self.proofreading_config()?;
        for unit in &ir.units {
            for segment in &unit.segments {
                for finding in
                    story_analysis::proofread_with_config(&segment.document.source, &proofreading)
                        .map_err(AppError::Domain)?
                {
                    let severity = match finding.severity.as_str() {
                        "error" => story_document::DiagnosticSeverity::Error,
                        "warning" => story_document::DiagnosticSeverity::Warning,
                        "information" | "info" => story_document::DiagnosticSeverity::Information,
                        "off" => continue,
                        other => {
                            return Err(AppError::Domain(format!(
                                "unsupported proofreading severity {other}"
                            )));
                        }
                    };
                    diagnostics.push(story_document::CompileDiagnostic {
                        code: finding.category,
                        category: "mechanical-proofreading".into(),
                        severity,
                        effective_level: None,
                        message: finding.message,
                        remediation_hint: None,
                        source_entity_id: Some(segment.source_entity_id.clone()),
                        source_range: Some(story_document::SourceRange {
                            start: finding.byte_range.start,
                            end: finding.byte_range.end,
                        }),
                        generated_file: None,
                        generated_line: None,
                        suppressed_by: None,
                        suppressed: false,
                    });
                }
            }
        }
        if proofreading.grammar.compile_enabled {
            let project_language = ir.language_code.as_deref().unwrap_or("en-GB");
            for unit in &ir.units {
                for segment in &unit.segments {
                    let base_language = unit.language_code.as_deref().unwrap_or(project_language);
                    let overrides = segment
                        .language_spans
                        .iter()
                        .map(|span| {
                            let start = usize::try_from(span.start_byte).map_err(|_| {
                                AppError::Domain(
                                    "compile language span exceeds address space".into(),
                                )
                            })?;
                            let end = usize::try_from(span.end_byte).map_err(|_| {
                                AppError::Domain(
                                    "compile language span exceeds address space".into(),
                                )
                            })?;
                            Ok((start..end, span.language_code.clone()))
                        })
                        .collect::<Result<Vec<_>>>()?;
                    let report = story_analysis::grammar_check_with_passage_languages_and_config(
                        &segment.document.source,
                        base_language,
                        &overrides,
                        &proofreading.grammar,
                    )
                    .map_err(AppError::Domain)?;
                    for localized in report.findings {
                        let finding = localized.finding;
                        let severity = match finding.severity.as_str() {
                            "error" => story_document::DiagnosticSeverity::Error,
                            "warning" => story_document::DiagnosticSeverity::Warning,
                            "information" | "info" => {
                                story_document::DiagnosticSeverity::Information
                            }
                            "suggestion" => story_document::DiagnosticSeverity::Information,
                            "off" => continue,
                            other => {
                                return Err(AppError::Domain(format!(
                                    "unsupported grammar severity {other}"
                                )));
                            }
                        };
                        diagnostics.push(story_document::CompileDiagnostic {
                            code: finding.category,
                            category: "grammar".into(),
                            severity,
                            effective_level: None,
                            message: format!("{} [{}]", finding.message, localized.language),
                            remediation_hint: finding.suggestions.first().cloned(),
                            source_entity_id: Some(segment.source_entity_id.clone()),
                            source_range: Some(story_document::SourceRange {
                                start: finding.byte_range.start,
                                end: finding.byte_range.end,
                            }),
                            generated_file: None,
                            generated_line: None,
                            suppressed_by: None,
                            suppressed: false,
                        });
                    }
                    for language in report.unsupported_languages {
                        diagnostics.push(story_document::CompileDiagnostic {
                            code: "grammar-language-unsupported".into(),
                            category: "grammar-capability".into(),
                            severity: story_document::DiagnosticSeverity::Information,
                            effective_level: None,
                            message: format!(
                                "Grammar check unavailable for {language}; spelling checks remain available"
                            ),
                            remediation_hint: None,
                            source_entity_id: Some(segment.source_entity_id.clone()),
                            source_range: None,
                            generated_file: None,
                            generated_line: None,
                            suppressed_by: None,
                            suppressed: false,
                        });
                    }
                }
            }
        }
        let chronology_enabled = self.chronology_preferences()?.enabled;
        let plotline_gap_threshold = policy.minimum_plotline_gap_scenes.or(match policy.preset {
            story_document::DiagnosticPreset::Thorough => Some(8),
            story_document::DiagnosticPreset::Extended => Some(4),
            story_document::DiagnosticPreset::Pedantic => Some(1),
            story_document::DiagnosticPreset::Quiet
            | story_document::DiagnosticPreset::Standard => None,
        });
        if plotline_gap_threshold.is_some() || chronology_enabled {
            let scenes = self.analytics_dataset()?;
            if let Some(threshold) = plotline_gap_threshold {
                for gap in story_analysis::subplot_gaps(&scenes, threshold as usize) {
                    diagnostics.push(Self::source_compile_diagnostic(
                        "PLOT001",
                        "plotting",
                        story_document::DiagnosticSeverity::Information,
                        format!(
                            "plotline '{}' has a gap of {} intervening scene(s), meeting the configured {}-scene threshold",
                            gap.plotline_name, gap.intervening_scenes, threshold
                        ),
                        Some(gap.from_scene_id),
                        Some("Review the recorded gap against the intended subplot rhythm"),
                    ));
                }
            }
            if chronology_enabled {
                for finding in story_analysis::character_chronology_findings(&scenes) {
                    let (code, severity, label) = match finding.status {
                        story_analysis::CharacterChronologyStatus::DefiniteOverlap => (
                            "CHR001",
                            story_document::DiagnosticSeverity::Warning,
                            "recorded character intervals overlap",
                        ),
                        story_analysis::CharacterChronologyStatus::PossibleOverlap => (
                            "CHR002",
                            story_document::DiagnosticSeverity::Information,
                            "recorded character intervals may overlap",
                        ),
                        story_analysis::CharacterChronologyStatus::Unverified => (
                            "CHR003",
                            story_document::DiagnosticSeverity::Information,
                            "character chronology cannot be verified from incomplete times",
                        ),
                    };
                    diagnostics.push(Self::source_compile_diagnostic(
                        code,
                        "chronology",
                        severity,
                        format!(
                            "{label} in scenes {} and {} for character record(s) {}",
                            finding.first_scene_id,
                            finding.second_scene_id,
                            finding.shared_character_ids.join(", ")
                        ),
                        Some(finding.first_scene_id),
                        Some("Review both recorded story-time intervals and participation roles"),
                    ));
                }
                for finding in self.inspect_location_incompatibilities()? {
                    let (code, severity, label) = match finding.status {
                        story_analysis::LocationRuleFindingStatus::DefiniteConflict => (
                            "LOC001",
                            story_document::DiagnosticSeverity::Warning,
                            "explicit incompatible-location rule conflicts with the recorded intervals",
                        ),
                        story_analysis::LocationRuleFindingStatus::PossibleConflict => (
                            "LOC002",
                            story_document::DiagnosticSeverity::Information,
                            "explicit incompatible-location rule may conflict with the recorded intervals",
                        ),
                        story_analysis::LocationRuleFindingStatus::Unverified => (
                            "LOC003",
                            story_document::DiagnosticSeverity::Information,
                            "explicit incompatible-location rule cannot be verified from incomplete times",
                        ),
                    };
                    diagnostics.push(Self::source_compile_diagnostic(
                        code,
                        "continuity",
                        severity,
                        format!(
                            "{label}: {} between scenes {} and {}",
                            finding.description, finding.first_scene_id, finding.second_scene_id
                        ),
                        Some(finding.first_scene_id),
                        Some("Review the rule, location assignments, and story-time intervals"),
                    ));
                }
                let event_scene_ids = scenes
                    .iter()
                    .flat_map(|scene| {
                        scene
                            .events
                            .iter()
                            .map(move |event| (event.id.clone(), scene.scene_id.clone()))
                    })
                    .collect::<std::collections::BTreeMap<_, _>>();
                for (dependency, result) in self.inspect_event_dependencies()? {
                    let (code, severity) = match result.status {
                        story_analysis::InspectionStatus::Fail => {
                            ("EVT001", story_document::DiagnosticSeverity::Warning)
                        }
                        story_analysis::InspectionStatus::Unknown => {
                            ("EVT002", story_document::DiagnosticSeverity::Information)
                        }
                        story_analysis::InspectionStatus::Pass
                        | story_analysis::InspectionStatus::Skip => continue,
                    };
                    let source = event_scene_ids
                        .get(&dependency.predecessor.to_string())
                        .or_else(|| event_scene_ids.get(&dependency.successor.to_string()))
                        .cloned();
                    diagnostics.push(Self::source_compile_diagnostic(
                        code,
                        "chronology",
                        severity,
                        format!(
                            "recorded event prerequisite is {:?}: {}",
                            result.status, result.assertion
                        ),
                        source,
                        Some("Review the prerequisite relation and both event times"),
                    ));
                }
            }
        }
        self.apply_diagnostic_suppressions(&mut diagnostics)?;
        Ok(diagnostics)
    }

    fn source_compile_diagnostic(
        code: &str,
        category: &str,
        severity: story_document::DiagnosticSeverity,
        message: String,
        source_entity_id: Option<String>,
        remediation_hint: Option<&str>,
    ) -> story_document::CompileDiagnostic {
        story_document::CompileDiagnostic {
            code: code.into(),
            category: category.into(),
            severity,
            effective_level: None,
            message,
            remediation_hint: remediation_hint.map(str::to_owned),
            source_entity_id,
            source_range: None,
            generated_file: None,
            generated_line: None,
            suppressed_by: None,
            suppressed: false,
        }
    }

    fn apply_diagnostic_suppressions(
        &self,
        diagnostics: &mut [story_document::CompileDiagnostic],
    ) -> Result<()> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis()
            .min(i64::MAX as u128) as i64;
        let suppressions = self.store.list_diagnostic_suppressions()?;
        for suppression in suppressions {
            if suppression.status == "revoked" {
                continue;
            }
            let source_match = diagnostics.iter().any(|diagnostic| {
                diagnostic.code == suppression.rule_id
                    && match suppression.scope.as_str() {
                        "rule" => true,
                        "scene" => diagnostic.source_entity_id == suppression.scene_id,
                        "finding" => {
                            diagnostic.source_entity_id == suppression.scene_id
                                && Some(diagnostic.finding_fingerprint())
                                    == suppression.finding_fingerprint
                        }
                        _ => false,
                    }
            });
            let state = if suppression
                .expires_unix_ms
                .is_some_and(|expiry| expiry <= now)
            {
                "expired"
            } else if source_match || suppression.scope == "rule" {
                "active"
            } else {
                "stale"
            };
            self.store
                .update_diagnostic_suppression_state(&suppression.id, state, now)?;
            if state != "active" {
                continue;
            }
            if suppression.scope == "rule" || source_match {
                for diagnostic in diagnostics.iter_mut().filter(|diagnostic| {
                    diagnostic.code == suppression.rule_id
                        && match suppression.scope.as_str() {
                            "rule" => true,
                            "scene" => diagnostic.source_entity_id == suppression.scene_id,
                            "finding" => {
                                diagnostic.source_entity_id == suppression.scene_id
                                    && Some(diagnostic.finding_fingerprint())
                                        == suppression.finding_fingerprint
                            }
                            _ => false,
                        }
                        && !matches!(diagnostic.category.as_str(), "renderer" | "operational")
                }) {
                    diagnostic.suppressed = true;
                    diagnostic.suppressed_by = Some(suppression.id.clone());
                }
            }
        }
        Ok(())
    }
    fn compile_source_fingerprint(&self) -> Result<String> {
        let input = self.processing_input()?;
        let ir = story_pipeline::compile_ir(&input);
        let bytes = serde_json::to_vec(&ir).map_err(|error| {
            AppError::Domain(format!("serialize Compile source snapshot: {error}"))
        })?;
        Ok(compile_sha256(&bytes))
    }
    pub fn proofreading_config(&self) -> Result<story_analysis::ProofreadingConfig> {
        let path = self
            .store
            .project_root()
            .join(".writers-ide/diagnostics.toml");
        match std::fs::read_to_string(path) {
            Ok(source) => {
                story_analysis::ProofreadingConfig::from_toml(&source).map_err(AppError::Domain)
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                Ok(story_analysis::ProofreadingConfig::default())
            }
            Err(error) => Err(AppError::Domain(format!(
                "read diagnostics config: {error}"
            ))),
        }
    }
    pub fn proofread_text(&self, text: &str) -> Result<Vec<story_analysis::ProofreadingFinding>> {
        story_analysis::proofread_with_config(text, &self.proofreading_config()?)
            .map_err(AppError::Domain)
    }
    pub fn write_default_proofreading_config(&self) -> Result<std::path::PathBuf> {
        self.write_proofreading_config(story_analysis::ProofreadingPreset::Drafting)
    }
    pub fn write_proofreading_config(
        &self,
        preset: story_analysis::ProofreadingPreset,
    ) -> Result<std::path::PathBuf> {
        let path = self
            .store
            .project_root()
            .join(".writers-ide/diagnostics.toml");
        let source = story_analysis::ProofreadingConfig::preset(preset)
            .to_toml()
            .map_err(AppError::Domain)?;
        use std::io::Write;
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(|error| AppError::Domain(format!("create diagnostics config: {error}")))?;
        file.write_all(source.as_bytes())
            .and_then(|()| file.sync_all())
            .map_err(|error| AppError::Domain(format!("write diagnostics config: {error}")))?;
        Ok(path)
    }
    /// Persist validated project proofreading settings by replacing the TOML file atomically.
    pub fn save_proofreading_config(
        &self,
        config: &story_analysis::ProofreadingConfig,
    ) -> Result<std::path::PathBuf> {
        let source = config.to_toml().map_err(AppError::Domain)?;
        let path = self
            .store
            .project_root()
            .join(".writers-ide/diagnostics.toml");
        let parent = path
            .parent()
            .ok_or_else(|| AppError::Domain("invalid diagnostics configuration path".into()))?;
        fs::create_dir_all(parent)
            .map_err(|error| AppError::Domain(format!("create diagnostics directory: {error}")))?;
        let temp = parent.join(format!(".diagnostics-{}.tmp", uuid::Uuid::new_v4()));
        let write_result = (|| -> std::io::Result<()> {
            use std::io::Write;
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&temp)?;
            file.write_all(source.as_bytes())?;
            file.sync_all()?;
            fs::rename(&temp, &path)?;
            fs::File::open(parent)?.sync_all()?;
            Ok(())
        })();
        if let Err(error) = write_result {
            let _ = fs::remove_file(&temp);
            return Err(AppError::Domain(format!(
                "save diagnostics configuration: {error}"
            )));
        }
        Ok(path)
    }
    fn processing_input_mode(
        &self,
        expand_transclusions: bool,
    ) -> Result<story_pipeline::PipelineInput> {
        self.processing_input_mode_with_publication_overrides(
            expand_transclusions,
            &std::collections::BTreeMap::new(),
        )
    }

    fn processing_input_mode_with_publication_overrides(
        &self,
        expand_transclusions: bool,
        item_inclusion_overrides: &std::collections::BTreeMap<String, bool>,
    ) -> Result<story_pipeline::PipelineInput> {
        let project = self.get_project()?;
        let chronology_enabled = self.chronology_preferences()?.enabled;
        let analytics = self.analytics_dataset()?;
        let groups = self
            .store
            .list_structural_nodes()?
            .into_iter()
            .map(|node| story_pipeline::PipelineGroup {
                id: node.id.to_string(),
                parent_id: node.parent_id.map(|id| id.to_string()),
                parent_scene_id: node.parent_scene_id.map(|id| id.to_string()),
                position: node.position,
                kind: match node.kind.as_str() {
                    "section" => story_document::StructuralKind::Section,
                    "chapter" => story_document::StructuralKind::Chapter,
                    _ => story_document::StructuralKind::Group,
                },
                title: node.title,
            })
            .collect::<Vec<_>>();
        let group_parents = groups
            .iter()
            .map(|group| {
                (
                    group.id.as_str(),
                    group
                        .parent_id
                        .as_deref()
                        .or(group.parent_scene_id.as_deref()),
                )
            })
            .collect::<std::collections::BTreeMap<_, _>>();
        let resolve_inclusion = |unit_id: &str, parent_id: Option<&str>, canonical: bool| {
            if let Some(included) = item_inclusion_overrides.get(&format!("unit:{unit_id}")) {
                return *included;
            }
            let mut parent = parent_id;
            let mut visited = std::collections::BTreeSet::new();
            while let Some(id) = parent {
                if !visited.insert(id) {
                    break;
                }
                if let Some(included) = item_inclusion_overrides.get(&format!("group:{id}")) {
                    return *included;
                }
                parent = group_parents.get(id).copied().flatten();
            }
            canonical
        };
        let mut scenes = Vec::new();
        let mut content_units = Vec::new();
        for unit in self.store.list_content_units(false)? {
            let (text, _) = self.store.load_content_unit_text(unit.id)?;
            let language_code = Some(unit.effective_language_code(&project).to_owned());
            content_units.push(story_pipeline::PipelineContentUnit {
                id: unit.id.to_string(),
                parent_id: unit.parent_id.map(|id| id.to_string()),
                parent_scene_id: None,
                kind: match unit.kind {
                    ContentUnitKind::FrontMatter => story_document::ContentUnitKind::FrontMatter,
                    ContentUnitKind::SectionBody => story_document::ContentUnitKind::SectionBody,
                    ContentUnitKind::ChapterBody => story_document::ContentUnitKind::ChapterBody,
                    ContentUnitKind::BackMatter => story_document::ContentUnitKind::BackMatter,
                },
                title: unit.title,
                language_code,
                text,
                included: resolve_inclusion(
                    &unit.id.to_string(),
                    unit.parent_id.map(|id| id.to_string()).as_deref(),
                    unit.included,
                ),
            });
        }
        let scene_rows = self.store.list_scenes(false)?;
        let known_scene_ids = scene_rows
            .iter()
            .map(|row| row.scene.id.to_string())
            .collect::<Vec<_>>();
        let mut snapshots = 0usize;
        for row in scene_rows {
            let included = self.store.scene_is_included(row.scene.id)?;
            if !resolve_inclusion(
                &row.scene.id.to_string(),
                row.chapter_id.map(|id| id.to_string()).as_deref(),
                included,
            ) {
                continue;
            }
            let (text, _) = self.store.load_text(row.scene.id)?;
            let language_code = Some(row.scene.effective_language_code(&project).to_owned());
            let language_spans = self
                .store
                .list_passage_language_tags(row.scene.id)?
                .into_iter()
                .filter(|tag| tag.anchor.state == "current")
                .map(|tag| story_document::CompileLanguageSpan {
                    start_byte: tag.anchor.start_byte,
                    end_byte: tag.anchor.end_byte,
                    language_code: tag.language_code,
                })
                .collect();
            let expanded_passages = if expand_transclusions {
                Some(
                    self.store
                        .expand_document_inclusions(EntityRef::Scene(row.scene.id))?
                        .into_iter()
                        .map(|passage| story_pipeline::PipelinePassage {
                            source_entity_id: format!(
                                "{}:{}",
                                passage.source.kind(),
                                passage.source.id()
                            ),
                            text: passage.text,
                        })
                        .collect::<Vec<_>>(),
                )
            } else {
                None
            };
            let expanded_text = expanded_passages.as_ref().map(|passages| {
                passages
                    .iter()
                    .map(|passage| passage.text.as_str())
                    .collect::<Vec<_>>()
                    .join("\n\n---\n\n")
            });
            let (start_boundary, end_boundary) =
                self.store.scene_interval_boundaries(row.scene.id)?;
            let linked = analytics
                .iter()
                .find(|data| data.scene_id == row.scene.id.to_string());
            let characters = linked
                .map(|d| {
                    d.characters
                        .iter()
                        .map(|c| story_pipeline::PipelineCharacter {
                            id: c.id.clone(),
                            name: c.name.clone(),
                        })
                        .collect()
                })
                .unwrap_or_default();
            let plotlines = linked
                .map(|d| d.plotlines.iter().map(|p| p.name.clone()).collect())
                .unwrap_or_default();
            snapshots += self.store.list_snapshots(row.scene.id)?.len();
            scenes.push(story_pipeline::PipelineScene {
                id: row.scene.id.to_string(),
                chapter_id: row.chapter_id.map(|id| id.to_string()),
                parent_scene_id: row.parent_scene_id.map(|id| id.to_string()),
                position: row.position,
                title: row.scene.title,
                language_code,
                language_spans,
                text,
                expanded_text,
                expanded_passages,
                target_words: row.scene.target_words,
                word_count_policy: row.scene.word_count_policy,
                characters,
                plotlines,
                start: row.scene.start_time,
                end: row.scene.end_time,
                start_boundary,
                end_boundary,
            });
        }
        let events = self
            .store
            .list_events()?
            .into_iter()
            .map(|event| {
                let (start_boundary, end_boundary) =
                    self.store.story_event_interval_boundaries(event.id)?;
                Ok(story_pipeline::PipelineEvent {
                    id: event.id.to_string(),
                    title: event.title,
                    start: event.start,
                    end: event.end,
                    start_boundary,
                    end_boundary,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        let event_dependencies = self
            .store
            .list_event_dependencies()?
            .into_iter()
            .map(|dependency| story_pipeline::PipelineEventDependency {
                predecessor: dependency.predecessor.to_string(),
                successor: dependency.successor.to_string(),
                kind: dependency.kind,
            })
            .collect();
        let index_entries = self
            .store
            .list_semantic_index_entries()?
            .into_iter()
            .map(|record| story_document::CompileIndexEntry {
                id: record.entry.id.to_string(),
                scene_id: record.scene_id.to_string(),
                start_byte: record.start_byte,
                stale: record.anchor_state != "current",
                term: record.entry.term,
                subentry: record.entry.subentry,
                sort_as: record.entry.sort_as,
                see: record.entry.see,
                see_also: record.entry.see_also,
            })
            .collect();
        let mut cross_references = Vec::new();
        for record in self.store.list_scenes(false)? {
            for link in self
                .store
                .outgoing_links(EntityRef::Scene(record.scene.id))?
                .into_iter()
                .filter(|link| link.kind == LinkKind::Navigates)
            {
                if let EntityRef::Scene(source) = link.source {
                    let (target_scene, target_group) = match link.target {
                        EntityRef::Scene(target) => (Some(target), None),
                        EntityRef::Structural(target) => (None, Some(target)),
                        _ => continue,
                    };
                    let source_anchor = if let Some(anchor_id) = link.source_anchor {
                        self.store
                            .list_scene_anchors(source)?
                            .into_iter()
                            .find(|anchor| anchor.id == anchor_id)
                    } else {
                        None
                    };
                    let source_anchor_stale = link.source_anchor.is_some()
                        && source_anchor
                            .as_ref()
                            .is_none_or(|anchor| anchor.state != "current");
                    let target_anchor = if let (Some(target), Some(anchor_id)) =
                        (target_scene, link.target_anchor)
                    {
                        self.store
                            .list_scene_anchors(target)?
                            .into_iter()
                            .find(|anchor| anchor.id == anchor_id)
                    } else {
                        None
                    };
                    let target_anchor_stale = link.target_anchor.is_some()
                        && target_anchor
                            .as_ref()
                            .is_none_or(|anchor| anchor.state != "current");
                    cross_references.push(story_document::CompileCrossReference {
                        id: link.id.to_string(),
                        source_scene_id: source.to_string(),
                        target_scene_id: target_scene.map_or_else(String::new, |id| id.to_string()),
                        target_group_id: target_group.map(|id| id.to_string()),
                        label: link.label,
                        source_anchor_id: link.source_anchor.map(|anchor_id| anchor_id.to_string()),
                        source_anchor_start_byte: source_anchor
                            .as_ref()
                            .filter(|_| !source_anchor_stale)
                            .map(|anchor| anchor.start_byte),
                        source_anchor_quote: source_anchor
                            .as_ref()
                            .filter(|_| !source_anchor_stale)
                            .map(|anchor| anchor.quote.clone()),
                        source_anchor_stale,
                        target_anchor_id: link.target_anchor.map(|anchor_id| anchor_id.to_string()),
                        target_anchor_start_byte: target_anchor
                            .as_ref()
                            .filter(|_| !target_anchor_stale)
                            .map(|anchor| anchor.start_byte),
                        target_anchor_quote: target_anchor
                            .as_ref()
                            .filter(|_| !target_anchor_stale)
                            .map(|anchor| anchor.quote.clone()),
                        target_anchor_stale,
                    });
                }
            }
        }
        Ok(story_pipeline::PipelineInput {
            title: project.title,
            author: (!project.author.trim().is_empty()).then_some(project.author),
            language_code: Some(project.language_code.clone()),
            target_words: project.target_words,
            word_count_policy: project.word_count_policy,
            expand_transclusions,
            chronology_enabled,
            groups,
            content_units,
            scenes,
            known_scene_ids,
            events,
            event_dependencies,
            index_entries,
            cross_references,
            revision_summary: format!(
                "{} scenes; {snapshots} stored snapshots",
                self.store.list_scenes(false)?.len()
            ),
        })
    }
    pub fn run_processing(&self) -> Result<Vec<story_pipeline::StageReport>> {
        self.run_processing_stages(&story_pipeline::Stage::ALL, false)
    }
    pub fn run_processing_with_transclusions(&self) -> Result<Vec<story_pipeline::StageReport>> {
        self.run_processing_stages(&story_pipeline::Stage::ALL, true)
    }
    pub fn run_processing_stages(
        &self,
        stages: &[story_pipeline::Stage],
        expand_transclusions: bool,
    ) -> Result<Vec<story_pipeline::StageReport>> {
        let input = self.processing_input_mode(expand_transclusions)?;
        Ok(
            story_pipeline::PipelineRunner::new(self.store.project_root())
                .run_selected(&input, stages)?,
        )
    }
    pub fn run_processing_recipe(
        &self,
        recipe: &story_pipeline::ProcessingRecipe,
    ) -> Result<Vec<story_pipeline::StageReport>> {
        let input = self.processing_input_mode(recipe.expand_transclusions)?;
        Ok(
            story_pipeline::PipelineRunner::new(self.store.project_root())
                .run_recipe(&input, recipe)?,
        )
    }
    pub fn save_extraction_proposal(
        &self,
        filename: &str,
        json: &[u8],
    ) -> Result<std::path::PathBuf> {
        Ok(self.store.save_proposal_file(filename, json)?)
    }
    pub fn list_extraction_proposal_files(&self) -> Result<Vec<std::path::PathBuf>> {
        Ok(self.store.list_proposal_files()?)
    }
    pub fn load_extraction_proposal_file(&self, path: &Path) -> Result<(Vec<u8>, String)> {
        let bytes = self.store.load_proposal_file(path)?;
        let fingerprint = format!("{:x}", Sha256::digest(&bytes));
        Ok((bytes, fingerprint))
    }
    pub fn update_extraction_proposal_file(
        &self,
        path: &Path,
        expected_fingerprint: &str,
        json: &[u8],
    ) -> Result<()> {
        Ok(self
            .store
            .update_proposal_file(path, expected_fingerprint, json)?)
    }
    pub fn dismiss_extraction_claim(
        &self,
        proposal: &mut story_ollama::ProvisionalExtraction,
        claim_index: usize,
    ) -> Result<()> {
        let claim = proposal.claims.get_mut(claim_index).ok_or_else(|| {
            AppError::Domain(format!("claim index {claim_index} is out of range"))
        })?;
        if claim.approved {
            return Err(AppError::Domain(
                "an approved claim cannot be dismissed; retract it through knowledge management"
                    .into(),
            ));
        }
        claim.dismissed = true;
        Ok(())
    }
    /// Promotes exactly one evidence-anchored provisional claim after revalidating its source.
    pub fn approve_extraction_claim(
        &mut self,
        proposal: &story_ollama::ProvisionalExtraction,
        claim_index: usize,
    ) -> Result<KnowledgeClaimId> {
        let claim = proposal.claims.get(claim_index).ok_or_else(|| {
            AppError::Domain(format!("claim index {claim_index} is out of range"))
        })?;
        if claim.dismissed {
            return Err(AppError::Domain(
                "dismissed extraction claims cannot be approved".into(),
            ));
        }
        let (source_id, source_text) = match proposal.source_kind.as_str() {
            "scene" => {
                let id = SceneId(
                    proposal
                        .source_id
                        .parse::<uuid::Uuid>()
                        .map_err(|error| AppError::Domain(error.to_string()))?,
                );
                let (text, fingerprint) = self.load_scene_text(id)?;
                if fingerprint != proposal.source_fingerprint {
                    return Err(AppError::Domain(
                        "proposal source changed since extraction; regenerate or review the evidence".into(),
                    ));
                }
                (id.to_string(), text)
            }
            "reading" => {
                let id = ReadingId(
                    proposal
                        .source_id
                        .parse::<uuid::Uuid>()
                        .map_err(|error| AppError::Domain(error.to_string()))?,
                );
                let reading = self.get_reading_document(id)?;
                let text = reading.extracted_text;
                let fingerprint = format!("{:x}", Sha256::digest(text.as_bytes()));
                if fingerprint != proposal.source_fingerprint {
                    return Err(AppError::Domain(
                        "proposal reading source changed since extraction; regenerate or review the evidence".into(),
                    ));
                }
                (id.to_string(), text)
            }
            other => {
                return Err(AppError::Domain(format!(
                    "unsupported extraction source kind: {other}"
                )));
            }
        };
        if proposal.source_length_bytes != source_text.len() {
            return Err(AppError::Domain(
                "proposal source length no longer matches its source".into(),
            ));
        }
        let start = claim
            .evidence_start_byte
            .ok_or_else(|| AppError::Domain("claim has no source evidence offset".into()))?;
        let end = claim
            .evidence_end_byte
            .ok_or_else(|| AppError::Domain("claim has no source evidence end offset".into()))?;
        let evidence = source_text
            .get(start..end)
            .ok_or_else(|| AppError::Domain("claim evidence offsets are invalid".into()))?;
        if evidence != claim.claim.evidence_quote || evidence.is_empty() {
            return Err(AppError::Domain(
                "claim evidence no longer matches its exact source passage".into(),
            ));
        }
        let matches_existing = |existing: &ApprovedKnowledgeClaim| {
            existing.source_kind == proposal.source_kind
                && existing.source_id == source_id
                && existing.source_fingerprint == proposal.source_fingerprint
                && existing.evidence_start_byte == start
                && existing.evidence_end_byte == end
                && existing.kind == claim.claim.kind
                && existing.name == claim.claim.name
                && existing.claim == claim.claim.claim
        };
        if let Some(existing) = self
            .store
            .list_approved_knowledge_claims()?
            .into_iter()
            .find(matches_existing)
        {
            return Ok(existing.id);
        }
        if claim.claim.kind.trim().is_empty()
            || claim.claim.name.trim().is_empty()
            || claim.claim.claim.trim().is_empty()
        {
            return Err(AppError::Domain(
                "approved claim kind, name, and statement must be non-empty".into(),
            ));
        }
        let approved_at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|error| AppError::Domain(error.to_string()))?;
        let record = ApprovedKnowledgeClaim {
            id: KnowledgeClaimId::new(),
            kind: claim.claim.kind.clone(),
            name: claim.claim.name.clone(),
            claim: claim.claim.claim.clone(),
            approximate_story_time: claim.claim.approximate_story_time.clone(),
            source_kind: proposal.source_kind.clone(),
            source_id,
            source_fingerprint: proposal.source_fingerprint.clone(),
            source_length_bytes: proposal.source_length_bytes,
            evidence_quote: claim.claim.evidence_quote.clone(),
            evidence_start_byte: start,
            evidence_end_byte: end,
            model: proposal.model.clone(),
            approved_at: format!(
                "{:010}.{:03}",
                approved_at.as_secs(),
                approved_at.subsec_millis()
            ),
        };
        self.store.add_approved_knowledge_claim(&record)?;
        Ok(record.id)
    }
    pub fn list_approved_knowledge_claims(&self) -> Result<Vec<ApprovedKnowledgeClaim>> {
        Ok(self.store.list_approved_knowledge_claims()?)
    }
    pub fn extract_with_ollama(
        &self,
        source_kind: &str,
        source_id: &str,
        model: &str,
        endpoint: &str,
    ) -> Result<story_ollama::ProvisionalExtraction> {
        let project = self.get_project()?;
        let (source, language_code, passage_languages) = match source_kind {
            "scene" => {
                let scene_id = SceneId(
                    source_id
                        .parse::<uuid::Uuid>()
                        .map_err(|e| AppError::Domain(e.to_string()))?,
                );
                let scene = self.get_scene(scene_id)?;
                let passage_languages = self
                    .store
                    .list_passage_language_tags(scene_id)?
                    .into_iter()
                    .filter(|tag| tag.anchor.state == "current")
                    .map(|tag| {
                        Ok(story_ollama::LanguageContextSpan {
                            start_byte: usize::try_from(tag.anchor.start_byte)
                                .map_err(|error| AppError::Domain(error.to_string()))?,
                            end_byte: usize::try_from(tag.anchor.end_byte)
                                .map_err(|error| AppError::Domain(error.to_string()))?,
                            language_code: tag.language_code,
                        })
                    })
                    .collect::<Result<Vec<_>>>()?;
                (
                    self.load_scene_text(scene_id)?.0,
                    scene.scene.effective_language_code(&project).to_owned(),
                    passage_languages,
                )
            }
            "reading" => {
                let document = self.get_reading_document(ReadingId(
                    source_id
                        .parse::<uuid::Uuid>()
                        .map_err(|e| AppError::Domain(e.to_string()))?,
                ))?;
                (
                    document.extracted_text,
                    document.language_code.unwrap_or(project.language_code),
                    Vec::new(),
                )
            }
            _ => {
                return Err(AppError::Domain(
                    "source kind must be scene or reading".into(),
                ));
            }
        };
        let result = story_ollama::OllamaClient::new(endpoint, model)
            .map_err(|e| AppError::Domain(e.to_string()))?
            .extract_with_language_context(&source, Some(&language_code), &passage_languages)
            .map_err(|e| AppError::Domain(e.to_string()))?;
        Ok(story_ollama::attach_provenance(
            source_kind,
            source_id,
            &source,
            model,
            result,
        ))
    }
    pub fn create_snapshot(&mut self, scene: SceneId, label: &str) -> Result<SnapshotId> {
        Ok(self.store.create_snapshot(scene, label)?)
    }
    pub fn create_snapshot_from_text(
        &mut self,
        scene: SceneId,
        label: &str,
        text: &str,
        expected_hash: &str,
    ) -> Result<SnapshotId> {
        Ok(self
            .store
            .create_snapshot_from_text(scene, label, text, expected_hash)?)
    }
    pub fn list_snapshots(&self, scene: SceneId) -> Result<Vec<story_storage::SnapshotRecord>> {
        Ok(self.store.list_snapshots(scene)?)
    }
    pub fn load_snapshot(
        &self,
        snapshot: SnapshotId,
    ) -> Result<(story_storage::SnapshotRecord, String)> {
        Ok(self.store.load_snapshot(snapshot)?)
    }
    pub fn diff_snapshot(
        &self,
        scene: SceneId,
        snapshot: SnapshotId,
    ) -> Result<Vec<story_storage::SnapshotDiffLine>> {
        Ok(self.store.diff_snapshot(scene, snapshot)?)
    }
    pub fn restore_snapshot(
        &mut self,
        scene: SceneId,
        snapshot: SnapshotId,
        expected_hash: &str,
    ) -> Result<String> {
        Ok(self
            .store
            .restore_snapshot(scene, snapshot, expected_hash)?)
    }
    pub fn restore_snapshot_lines(
        &mut self,
        scene: SceneId,
        snapshot: SnapshotId,
        expected_hash: &str,
        selection: SnapshotRestoreSelection,
    ) -> Result<String> {
        Ok(self
            .store
            .restore_snapshot_lines(scene, snapshot, expected_hash, selection)?)
    }
    pub fn update_scene_metadata(&mut self, scene: &Scene) -> Result<()> {
        Ok(self.store.update_scene(scene)?)
    }
    pub fn update_scene_statuses(
        &mut self,
        scenes: &[SceneId],
        status: story_core::SceneStatus,
    ) -> Result<()> {
        Ok(self.store.update_scene_statuses(scenes, status)?)
    }
    pub fn update_scene_target_words(
        &mut self,
        scenes: &[SceneId],
        target_words: Option<u64>,
    ) -> Result<()> {
        Ok(self.store.update_scene_target_words(scenes, target_words)?)
    }
    pub fn update_scene_synopses(&mut self, scenes: &[SceneId], synopsis: &str) -> Result<()> {
        Ok(self.store.update_scene_synopses(scenes, synopsis)?)
    }
    pub fn update_scene_purposes(&mut self, scenes: &[SceneId], purpose: &str) -> Result<()> {
        Ok(self.store.update_scene_purposes(scenes, purpose)?)
    }
    pub fn update_scene_goals(&mut self, scenes: &[SceneId], goal: &str) -> Result<()> {
        Ok(self.store.update_scene_goals(scenes, goal)?)
    }
    pub fn update_scene_outcomes(&mut self, scenes: &[SceneId], outcome: &str) -> Result<()> {
        Ok(self.store.update_scene_outcomes(scenes, outcome)?)
    }
    pub fn update_scene_pov_characters(
        &mut self,
        scenes: &[SceneId],
        character: Option<story_core::CharacterId>,
    ) -> Result<()> {
        Ok(self.store.update_scene_pov_characters(scenes, character)?)
    }
    pub fn update_scene_start_locations(
        &mut self,
        scenes: &[SceneId],
        location: Option<story_core::LocationId>,
    ) -> Result<()> {
        Ok(self.store.update_scene_start_locations(scenes, location)?)
    }
    pub fn update_scene_end_locations(
        &mut self,
        scenes: &[SceneId],
        location: Option<story_core::LocationId>,
    ) -> Result<()> {
        Ok(self.store.update_scene_end_locations(scenes, location)?)
    }
    pub fn move_scene(&mut self, scene: SceneId, destination: NodeId, position: u32) -> Result<()> {
        Ok(self.store.move_scene(scene, destination, position)?)
    }
    pub fn move_scene_to_book(&mut self, scene: SceneId, position: u32) -> Result<()> {
        Ok(self.store.move_scene_to_book(scene, position)?)
    }
    pub fn move_scene_to_scene(
        &mut self,
        scene: SceneId,
        parent: SceneId,
        position: u32,
    ) -> Result<()> {
        Ok(self.store.move_scene_to_scene(scene, parent, position)?)
    }
    pub fn reorder_scene(&mut self, scene: SceneId, position: u32) -> Result<()> {
        let record = self.store.get_scene(scene)?;
        if let Some(chapter) = record.chapter_id {
            Ok(self.store.move_scene(scene, chapter, position)?)
        } else if record.position.is_some() {
            Ok(self.store.move_scene_to_book(scene, position)?)
        } else {
            Err(AppError::Domain("scene has no manuscript placement".into()))
        }
    }
    pub fn archive_scene(&mut self, id: SceneId) -> Result<()> {
        Ok(self.store.archive_scene(id)?)
    }
    pub fn restore_archived_scene(&mut self, id: SceneId) -> Result<()> {
        Ok(self.store.restore_archived_scene(id)?)
    }
    pub fn scene_character_analytics(&self, id: SceneId) -> Result<Vec<(String, String, String)>> {
        Ok(self.store.scene_character_analytics(id)?)
    }
    pub fn scene_character_participation(
        &self,
        id: SceneId,
    ) -> Result<Vec<(CharacterId, ParticipationRole)>> {
        Ok(self.store.scene_character_participation(id)?)
    }
    pub fn create_character(&mut self, name: &str) -> Result<CharacterId> {
        let id = CharacterId::new();
        self.store.add_character(id, name)?;
        Ok(id)
    }
    /// Create a complete Character record through the application boundary.
    /// External integrations must use this service instead of accessing the
    /// project database directly.
    pub fn create_character_record(&mut self, character: &Character) -> Result<CharacterId> {
        self.create_character_records_from_plugin(std::slice::from_ref(character))?
            .into_iter()
            .next()
            .ok_or_else(|| {
                StorageError::Invalid("Character creation returned no identity".into()).into()
            })
    }

    /// Create a bounded group of proposed Character dossiers as one storage
    /// transaction and one guarded Undo/Redo operation.
    pub fn create_character_records_from_plugin(
        &mut self,
        characters: &[Character],
    ) -> Result<Vec<CharacterId>> {
        let mut canonical = Vec::with_capacity(characters.len());
        for character in characters {
            let mut value = character.clone();
            value.full_name = value.full_name.trim().to_owned();
            value.preferred_name = value.preferred_name.trim().to_owned();
            value.aliases = value
                .aliases
                .iter()
                .map(|alias| alias.trim().to_owned())
                .collect();
            value.aliases.sort_by_key(|alias| alias.to_lowercase());
            canonical.push(value);
        }
        self.store.add_character_records(&canonical)?;
        self.last_plugin_character_association = None;
        self.last_plugin_character_relationship = None;
        self.last_plugin_character_update = None;
        self.last_plugin_custom_metadata = None;
        let mut created = Vec::with_capacity(canonical.len());
        for character in canonical {
            let custom_metadata = self
                .store
                .custom_field_values_for_owner(CustomFieldOwner::Character(character.id))?;
            created.push(PluginCharacterCreationEntry {
                character,
                custom_metadata,
            });
        }
        let ids = created
            .iter()
            .map(|entry| entry.character.id)
            .collect::<Vec<_>>();
        self.last_plugin_character_creation = Some(PluginCharacterCreationUndo {
            characters: created,
            applied: true,
        });
        Ok(ids)
    }
    pub fn can_undo_plugin_character_creation(&self) -> bool {
        self.last_plugin_character_creation
            .as_ref()
            .is_some_and(|undo| undo.applied)
    }
    pub fn can_redo_plugin_character_creation(&self) -> bool {
        self.last_plugin_character_creation
            .as_ref()
            .is_some_and(|undo| !undo.applied)
    }
    pub fn undo_plugin_character_creation(&mut self) -> Result<Option<CharacterId>> {
        let Some(undo) = self.last_plugin_character_creation.clone() else {
            return Ok(None);
        };
        if !undo.applied {
            return Ok(None);
        }
        let expected = undo
            .characters
            .iter()
            .map(|entry| {
                (
                    entry.character.clone(),
                    entry
                        .custom_metadata
                        .iter()
                        .map(|(definition, value)| (definition.id, value.clone()))
                        .collect(),
                )
            })
            .collect::<Vec<_>>();
        self.store
            .delete_character_records_if_unchanged(&expected)?;
        if let Some(current) = self.last_plugin_character_creation.as_mut() {
            current.applied = false;
        }
        Ok(undo.characters.first().map(|entry| entry.character.id))
    }
    pub fn redo_plugin_character_creation(&mut self) -> Result<Option<CharacterId>> {
        let Some(undo) = self.last_plugin_character_creation.clone() else {
            return Ok(None);
        };
        if undo.applied {
            return Ok(None);
        }
        let current_definitions = self
            .store
            .custom_field_definitions_for_owner(CustomFieldOwnerKind::Character)?;
        let expected_definitions = undo
            .characters
            .first()
            .map(|entry| {
                entry
                    .custom_metadata
                    .iter()
                    .map(|(definition, _)| definition.clone())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        if current_definitions != expected_definitions {
            return Err(StorageError::Conflict(
                "Character metadata definitions changed while the creation was undone; redo was refused".into(),
            ).into());
        }
        self.store.add_character_records(
            &undo
                .characters
                .iter()
                .map(|entry| entry.character.clone())
                .collect::<Vec<_>>(),
        )?;
        if let Some(current) = self.last_plugin_character_creation.as_mut() {
            current.applied = true;
        }
        Ok(undo.characters.first().map(|entry| entry.character.id))
    }
    /// Add a Character to one active Scene through the normal project service.
    /// The inverse is guarded by the full participant set so Undo cannot
    /// silently overwrite later author edits.
    pub fn associate_character_from_plugin(
        &mut self,
        scene: SceneId,
        character: CharacterId,
    ) -> Result<bool> {
        Ok(self
            .associate_characters_from_plugin(scene, &[character])?
            .is_some())
    }

    /// Add a bounded set of Characters to one Scene using one canonical
    /// service write and one conflict-checked Undo/Redo operation.
    pub fn associate_characters_from_plugin(
        &mut self,
        scene: SceneId,
        characters: &[CharacterId],
    ) -> Result<Option<CharacterId>> {
        if characters.is_empty() || characters.len() > 100 {
            return Err(StorageError::Invalid(
                "a plugin Character association batch must contain between 1 and 100 Characters"
                    .into(),
            )
            .into());
        }
        self.get_scene(scene)?;
        let mut unique = BTreeSet::new();
        for character in characters {
            if !unique.insert(*character) {
                return Err(AppError::Domain(
                    "Character association batch contains a duplicate Character".into(),
                ));
            }
            self.get_character(*character)?;
        }
        let mut before = self.scene_character_participation(scene)?;
        before.sort_by_key(|(id, _)| id.to_string());
        if characters
            .iter()
            .any(|character| before.iter().any(|(id, _)| id == character))
        {
            return Err(AppError::Domain(
                "a Character in the association batch is already associated with this Scene".into(),
            ));
        }
        let mut after = before.clone();
        after.extend(
            characters
                .iter()
                .copied()
                .map(|character| (character, ParticipationRole::Mentioned)),
        );
        after.sort_by_key(|(id, _)| id.to_string());
        self.set_scene_characters(scene, &after)?;
        self.last_plugin_character_creation = None;
        self.last_plugin_character_relationship = None;
        self.last_plugin_character_update = None;
        self.last_plugin_custom_metadata = None;
        self.last_plugin_character_association = Some(PluginCharacterAssociationUndo {
            scene,
            characters: characters.to_vec(),
            before,
            after,
            applied: true,
        });
        Ok(characters.first().copied())
    }
    pub fn can_undo_plugin_character_association(&self) -> bool {
        self.last_plugin_character_association
            .as_ref()
            .is_some_and(|undo| undo.applied)
    }
    pub fn can_redo_plugin_character_association(&self) -> bool {
        self.last_plugin_character_association
            .as_ref()
            .is_some_and(|undo| !undo.applied)
    }
    pub fn undo_plugin_character_association(&mut self) -> Result<Option<CharacterId>> {
        let Some(undo) = self.last_plugin_character_association.clone() else {
            return Ok(None);
        };
        if !undo.applied {
            return Ok(None);
        }
        let mut current = self.scene_character_participation(undo.scene)?;
        current.sort_by_key(|(id, _)| id.to_string());
        if current != undo.after {
            return Err(StorageError::Conflict(
                "Scene character associations changed after plugin association; Undo was refused to preserve those edits".into(),
            )
            .into());
        }
        self.set_scene_characters(undo.scene, &undo.before)?;
        if let Some(current) = self.last_plugin_character_association.as_mut() {
            current.applied = false;
        }
        Ok(undo.characters.first().copied())
    }
    pub fn redo_plugin_character_association(&mut self) -> Result<Option<CharacterId>> {
        let Some(undo) = self.last_plugin_character_association.clone() else {
            return Ok(None);
        };
        if undo.applied {
            return Ok(None);
        }
        let mut current = self.scene_character_participation(undo.scene)?;
        current.sort_by_key(|(id, _)| id.to_string());
        if current != undo.before {
            return Err(StorageError::Conflict(
                "Scene character associations changed after plugin Undo; Redo was refused to preserve those edits".into(),
            )
            .into());
        }
        self.set_scene_characters(undo.scene, &undo.after)?;
        if let Some(current) = self.last_plugin_character_association.as_mut() {
            current.applied = true;
        }
        Ok(undo.characters.first().copied())
    }
    /// Set one directed Character relationship through WIDE's application
    /// service. Undo and Redo are refused when a later edit changed the edge.
    pub fn set_character_relationship_from_plugin(
        &mut self,
        after: &CharacterRelationship,
    ) -> Result<()> {
        self.set_character_relationships_from_plugin(std::slice::from_ref(after))
    }

    /// Apply a bounded set of directed plugin relationship proposals as one
    /// guarded persistence and Undo/Redo operation.
    pub fn set_character_relationships_from_plugin(
        &mut self,
        after: &[CharacterRelationship],
    ) -> Result<()> {
        if after.is_empty() || after.len() > 100 {
            return Err(StorageError::Invalid(
                "a plugin relationship batch must contain between 1 and 100 edges".into(),
            )
            .into());
        }
        let mut changes = Vec::with_capacity(after.len());
        for relationship in after {
            self.get_character(relationship.source_character_id)?;
            self.get_character(relationship.target_character_id)?;
            let before = self.store.character_relationship_record(
                relationship.source_character_id,
                relationship.target_character_id,
            )?;
            changes.push((before, Some(relationship.clone())));
        }
        self.store
            .apply_character_relationship_changes_if_unchanged(&changes)?;
        self.last_plugin_character_creation = None;
        self.last_plugin_character_association = None;
        self.last_plugin_character_update = None;
        self.last_plugin_custom_metadata = None;
        self.last_plugin_character_relationship = Some(PluginCharacterRelationshipUndo {
            changes,
            applied: true,
        });
        Ok(())
    }
    pub fn can_undo_plugin_character_relationship(&self) -> bool {
        self.last_plugin_character_relationship
            .as_ref()
            .is_some_and(|undo| undo.applied)
    }
    pub fn can_redo_plugin_character_relationship(&self) -> bool {
        self.last_plugin_character_relationship
            .as_ref()
            .is_some_and(|undo| !undo.applied)
    }
    pub fn undo_plugin_character_relationship(&mut self) -> Result<bool> {
        let Some(undo) = self.last_plugin_character_relationship.clone() else {
            return Ok(false);
        };
        if !undo.applied {
            return Ok(false);
        }
        let reverse = undo
            .changes
            .iter()
            .map(|(before, after)| (after.clone(), before.clone()))
            .collect::<Vec<_>>();
        self.store
            .apply_character_relationship_changes_if_unchanged(&reverse)?;
        if let Some(current) = self.last_plugin_character_relationship.as_mut() {
            current.applied = false;
        }
        Ok(true)
    }
    pub fn redo_plugin_character_relationship(&mut self) -> Result<bool> {
        let Some(undo) = self.last_plugin_character_relationship.clone() else {
            return Ok(false);
        };
        if undo.applied {
            return Ok(false);
        }
        self.store
            .apply_character_relationship_changes_if_unchanged(&undo.changes)?;
        if let Some(current) = self.last_plugin_character_relationship.as_mut() {
            current.applied = true;
        }
        Ok(true)
    }
    pub fn get_character(&self, id: CharacterId) -> Result<story_core::Character> {
        Ok(self.store.get_character(id)?)
    }
    /// Return the result of applying a validated plugin dossier patch without
    /// persisting it. The plugin boundary uses this for its author-facing
    /// proposal preview; callers still apply only through the service below.
    pub fn preview_plugin_character_update(
        &self,
        id: CharacterId,
        fields: &BTreeMap<String, serde_json::Value>,
    ) -> Result<story_core::Character> {
        if fields.is_empty() || fields.len() > 24 {
            return Err(AppError::Domain(
                "Character update must contain between 1 and 24 fields".into(),
            ));
        }
        let mut character = self.get_character(id)?;
        for (field, value) in fields {
            if field == "aliases" {
                let aliases = value
                    .as_array()
                    .ok_or_else(|| AppError::Domain("aliases must be a list of strings".into()))?;
                if aliases.len() > 64
                    || aliases.iter().any(|alias| {
                        alias.as_str().is_none_or(|text| {
                            text.trim().is_empty() || text.len() > 256 || text.contains('\0')
                        })
                    })
                {
                    return Err(AppError::Domain(
                        "aliases must contain at most 64 non-empty strings of 256 bytes or fewer"
                            .into(),
                    ));
                }
            } else if field != "primary_plotline_id"
                && value
                    .as_str()
                    .is_some_and(|text| text.len() > 16 * 1024 || text.contains('\0'))
            {
                return Err(AppError::Domain(format!(
                    "Character field '{field}' exceeds limits or contains NUL"
                )));
            }
            let text = || {
                value.as_str().ok_or_else(|| {
                    AppError::Domain(format!("Character field '{field}' must be text"))
                })
            };
            match field.as_str() {
                "preferred_name" => character.preferred_name = text()?.trim().into(),
                "description" => character.description = text()?.into(),
                "background" => character.background = text()?.into(),
                "goals" => character.goals = text()?.into(),
                "motivations" => character.motivations = text()?.into(),
                "secrets" => character.secrets = text()?.into(),
                "internal_conflict" => character.internal_conflict = text()?.into(),
                "external_conflict" => character.external_conflict = text()?.into(),
                "status" => character.status = text()?.into(),
                "role" => {
                    character.role = match text()?.trim().to_ascii_lowercase().as_str() {
                        "major" => "major",
                        "supporting" => "supporting",
                        "walk_on" => "walk_on",
                        _ => {
                            return Err(AppError::Domain(
                                "role must be major, supporting, or walk_on".into(),
                            ));
                        }
                    }
                    .into();
                }
                "public_mask" => character.public_mask = text()?.into(),
                "vulnerability" => character.vulnerability = text()?.into(),
                "moral_boundary" => character.moral_boundary = text()?.into(),
                "notes" => character.notes = text()?.into(),
                "aliases" => {
                    let aliases = serde_json::from_value::<Vec<String>>(value.clone())
                        .map_err(|error| AppError::Domain(format!("invalid aliases: {error}")))?;
                    character.aliases = aliases
                        .into_iter()
                        .map(|alias| alias.trim().to_owned())
                        .filter(|alias| !alias.is_empty())
                        .collect();
                }
                "primary_plotline_id" => {
                    character.primary_plotline_id = match value {
                        serde_json::Value::Null => None,
                        serde_json::Value::String(id) => {
                            let id = PlotlineId(uuid::Uuid::parse_str(id).map_err(|error| {
                                AppError::Domain(format!("invalid plotline identity: {error}"))
                            })?);
                            if !self
                                .list_plotlines()?
                                .iter()
                                .any(|plotline| plotline.id == id)
                            {
                                return Err(AppError::Domain(
                                    "primary plotline does not exist in this project".into(),
                                ));
                            }
                            Some(id)
                        }
                        _ => {
                            return Err(AppError::Domain(
                                "primary_plotline_id must be a WIDE plotline identity or null"
                                    .into(),
                            ));
                        }
                    };
                }
                _ => {
                    return Err(AppError::Domain(format!(
                        "unsupported Character update field '{field}'"
                    )));
                }
            }
        }
        Ok(character)
    }
    /// Apply an author-approved partial Character dossier update. Undo and
    /// Redo compare only the fields changed by this proposal, so unrelated
    /// later author edits are retained while conflicts on targeted fields fail
    /// closed.
    pub fn update_character_from_plugin(
        &mut self,
        id: CharacterId,
        fields: &BTreeMap<String, serde_json::Value>,
    ) -> Result<()> {
        let before = self.get_character(id)?;
        let after = self.preview_plugin_character_update(id, fields)?;
        let changed_fields = fields.keys().cloned().collect::<BTreeSet<_>>();
        self.update_character(&after)?;
        self.last_plugin_character_creation = None;
        self.last_plugin_character_association = None;
        self.last_plugin_character_relationship = None;
        self.last_plugin_character_update = Some(PluginCharacterUpdateUndo {
            before,
            after,
            fields: changed_fields,
            applied: true,
        });
        Ok(())
    }
    pub fn can_undo_plugin_character_update(&self) -> bool {
        self.last_plugin_character_update
            .as_ref()
            .is_some_and(|undo| undo.applied)
    }
    pub fn can_redo_plugin_character_update(&self) -> bool {
        self.last_plugin_character_update
            .as_ref()
            .is_some_and(|undo| !undo.applied)
    }
    pub fn undo_plugin_character_update(&mut self) -> Result<bool> {
        let Some(undo) = self.last_plugin_character_update.clone() else {
            return Ok(false);
        };
        if !undo.applied {
            return Ok(false);
        }
        let mut current = self.get_character(undo.after.id)?;
        if !plugin_character_fields_match(&current, &undo.after, &undo.fields) {
            return Err(StorageError::Conflict(
                "a Character field changed after the plugin update; Undo was refused to preserve that edit".into(),
            )
            .into());
        }
        copy_plugin_character_fields(&mut current, &undo.before, &undo.fields);
        self.update_character(&current)?;
        if let Some(current) = self.last_plugin_character_update.as_mut() {
            current.applied = false;
        }
        Ok(true)
    }
    pub fn redo_plugin_character_update(&mut self) -> Result<bool> {
        let Some(undo) = self.last_plugin_character_update.clone() else {
            return Ok(false);
        };
        if undo.applied {
            return Ok(false);
        }
        let mut current = self.get_character(undo.before.id)?;
        if !plugin_character_fields_match(&current, &undo.before, &undo.fields) {
            return Err(StorageError::Conflict(
                "a Character field changed after plugin Undo; Redo was refused to preserve that edit".into(),
            )
            .into());
        }
        copy_plugin_character_fields(&mut current, &undo.after, &undo.fields);
        self.update_character(&current)?;
        if let Some(current) = self.last_plugin_character_update.as_mut() {
            current.applied = true;
        }
        Ok(true)
    }
    pub fn update_character(&mut self, character: &story_core::Character) -> Result<()> {
        Ok(self.store.update_character(character)?)
    }
    pub fn set_character_field(&mut self, id: CharacterId, field: &str, value: &str) -> Result<()> {
        let mut character = self.get_character(id)?;
        match field {
            "full_name" => character.full_name = value.into(),
            "preferred_name" => character.preferred_name = value.into(),
            "description" => character.description = value.into(),
            "background" => character.background = value.into(),
            "goals" => character.goals = value.into(),
            "motivations" => character.motivations = value.into(),
            "secrets" => character.secrets = value.into(),
            "internal_conflict" => character.internal_conflict = value.into(),
            "external_conflict" => character.external_conflict = value.into(),
            "status" => character.status = value.into(),
            "role" => {
                character.role = match value.trim().to_ascii_lowercase().as_str() {
                    "major" => "major",
                    "supporting" => "supporting",
                    "walk-on" | "walk_on" => "walk_on",
                    _ => {
                        return Err(AppError::Domain(
                            "role must be Major, Supporting, or Walk-on".into(),
                        ));
                    }
                }
                .into();
            }
            "public_mask" => character.public_mask = value.into(),
            "vulnerability" => character.vulnerability = value.into(),
            "moral_boundary" => character.moral_boundary = value.into(),
            "notes" => character.notes = value.into(),
            "primary_plotline_id" => {
                character.primary_plotline_id = if value.trim().is_empty() || value.trim() == "none"
                {
                    None
                } else {
                    let value = value.trim();
                    let id = value
                        .parse::<uuid::Uuid>()
                        .ok()
                        .map(PlotlineId)
                        .or_else(|| {
                            self.list_plotlines()
                                .ok()?
                                .into_iter()
                                .find_map(|plotline| {
                                    plotline
                                        .name
                                        .eq_ignore_ascii_case(value)
                                        .then_some(plotline.id)
                                })
                        })
                        .ok_or_else(|| {
                            AppError::Domain(format!(
                                "no plotline matches ‘{value}’; enter its name or identity"
                            ))
                        })?;
                    Some(id)
                };
            }
            _ => {
                return Err(AppError::Domain(format!(
                    "unknown character field '{field}'"
                )));
            }
        }
        self.update_character(&character)
    }
    pub fn add_character_alias(&mut self, id: CharacterId, alias: &str) -> Result<()> {
        let mut character = self.get_character(id)?;
        if character
            .aliases
            .iter()
            .any(|existing| existing.eq_ignore_ascii_case(alias.trim()))
        {
            return Err(AppError::Domain("character alias already exists".into()));
        }
        character.aliases.push(alias.into());
        self.update_character(&character)
    }
    pub fn remove_character_alias(&mut self, id: CharacterId, alias: &str) -> Result<()> {
        let mut character = self.get_character(id)?;
        let Some(index) = character
            .aliases
            .iter()
            .position(|existing| existing.eq_ignore_ascii_case(alias.trim()))
        else {
            return Err(AppError::Domain("character alias does not exist".into()));
        };
        character.aliases.remove(index);
        self.update_character(&character)
    }
    pub fn set_character_aliases(&mut self, id: CharacterId, aliases: &[String]) -> Result<()> {
        let mut character = self.get_character(id)?;
        let mut normalized = Vec::with_capacity(aliases.len());
        for alias in aliases {
            let alias = alias.trim();
            if alias.is_empty() {
                continue;
            }
            if normalized
                .iter()
                .any(|existing: &String| existing.eq_ignore_ascii_case(alias))
            {
                return Err(AppError::Domain(format!(
                    "character aliases must be unique; ‘{alias}’ appears more than once"
                )));
            }
            normalized.push(alias.to_owned());
        }
        character.aliases = normalized;
        self.update_character(&character)
    }
    pub fn create_location(&mut self, name: &str) -> Result<LocationId> {
        let id = LocationId::new();
        self.store.add_location(id, name)?;
        Ok(id)
    }
    pub fn get_location(&self, id: story_core::LocationId) -> Result<story_core::Location> {
        Ok(self.store.get_location(id)?)
    }
    pub fn update_location(&mut self, location: &story_core::Location) -> Result<()> {
        Ok(self.store.update_location(location)?)
    }
    pub fn create_plotline(&mut self, name: &str) -> Result<PlotlineId> {
        let id = PlotlineId::new();
        self.store.add_plotline(id, name)?;
        Ok(id)
    }
    pub fn link_character(
        &mut self,
        scene: SceneId,
        character: CharacterId,
        role: ParticipationRole,
    ) -> Result<()> {
        Ok(self.store.link_character(scene, character, role)?)
    }
    pub fn link_character_to_scenes(
        &mut self,
        scenes: &[SceneId],
        character: CharacterId,
        role: ParticipationRole,
    ) -> Result<()> {
        Ok(self
            .store
            .link_character_to_scenes(scenes, character, role)?)
    }
    pub fn set_scene_characters(
        &mut self,
        scene: SceneId,
        participants: &[(CharacterId, ParticipationRole)],
    ) -> Result<()> {
        Ok(self.store.set_scene_characters(scene, participants)?)
    }
    pub fn set_scene_characters_for_scenes(
        &mut self,
        scenes: &[SceneId],
        participants: &[(CharacterId, ParticipationRole)],
    ) -> Result<()> {
        Ok(self
            .store
            .set_scene_characters_for_scenes(scenes, participants)?)
    }
    pub fn set_scene_plotlines(
        &mut self,
        scene: SceneId,
        links: &[ScenePlotline],
        policy: WordAttributionPolicy,
    ) -> Result<()> {
        Ok(self.store.set_scene_plotlines(scene, links, policy)?)
    }
    pub fn link_plotline_to_scenes(
        &mut self,
        scenes: &[SceneId],
        plotline: story_core::PlotlineId,
    ) -> Result<()> {
        Ok(self.store.link_plotline_to_scenes(scenes, plotline)?)
    }
    pub fn set_scene_plotline_membership(
        &mut self,
        scenes: &[SceneId],
        plotlines: &[story_core::PlotlineId],
    ) -> Result<()> {
        Ok(self
            .store
            .set_scene_plotline_membership(scenes, plotlines)?)
    }
    pub fn scene_plotline_links(&self, scene: SceneId) -> Result<Vec<ScenePlotline>> {
        Ok(self.store.scene_plotline_links(scene)?)
    }
    pub fn add_event(&mut self, title: &str, source_time: &str) -> Result<EventId> {
        let id = EventId::new();
        self.store.add_event(id, title, source_time)?;
        Ok(id)
    }
    pub fn add_story_event(&mut self, event: &StoryEvent) -> Result<()> {
        Ok(self.store.add_story_event(event)?)
    }
    pub fn update_story_event(&mut self, event: &StoryEvent) -> Result<()> {
        Ok(self.store.update_story_event(event)?)
    }
    pub fn update_story_event_time(
        &mut self,
        id: EventId,
        start: story_core::StoryTime,
        end: story_core::StoryTime,
        source_time_text: &str,
    ) -> Result<()> {
        Ok(self
            .store
            .update_story_event_time(id, start, end, source_time_text)?)
    }
    pub fn story_event_interval(&self, id: EventId) -> Result<StoryInterval> {
        let event = self
            .store
            .list_events()?
            .into_iter()
            .find(|event| event.id == id)
            .ok_or_else(|| AppError::Domain(format!("story event {id} does not exist")))?;
        let (start_boundary, end_boundary) = self.store.story_event_interval_boundaries(id)?;
        Ok(StoryInterval {
            start: event.start,
            end: event.end,
            start_boundary,
            end_boundary,
        })
    }
    pub fn update_story_event_interval(
        &mut self,
        id: EventId,
        interval: StoryInterval,
    ) -> Result<()> {
        Ok(self.store.update_story_event_interval(id, interval)?)
    }
    pub fn link_event(&mut self, scene: SceneId, event: EventId, kind: &str) -> Result<()> {
        Ok(self.store.link_event(scene, event, kind)?)
    }
    pub fn set_scene_event_links(
        &mut self,
        scene: SceneId,
        links: &[(EventId, String)],
    ) -> Result<()> {
        Ok(self.store.set_scene_event_links(scene, links)?)
    }
    pub fn scene_event_links(&self, scene: SceneId) -> Result<Vec<(EventId, String)>> {
        Ok(self.store.scene_event_links(scene)?)
    }
    pub fn set_event_characters(
        &mut self,
        event: EventId,
        participants: &[EventCharacterParticipation],
    ) -> Result<()> {
        Ok(self.store.set_event_characters(event, participants)?)
    }
    pub fn event_characters(&self, event: EventId) -> Result<Vec<EventCharacterParticipation>> {
        Ok(self.store.event_characters(event)?)
    }
    pub fn set_event_locations(
        &mut self,
        event: EventId,
        locations: &[EventLocationAssociation],
    ) -> Result<()> {
        Ok(self.store.set_event_locations(event, locations)?)
    }
    pub fn set_event_relationships(
        &mut self,
        event: EventId,
        participants: &[EventCharacterParticipation],
        locations: &[EventLocationAssociation],
    ) -> Result<()> {
        Ok(self
            .store
            .set_event_relationships(event, participants, locations)?)
    }
    pub fn event_locations(&self, event: EventId) -> Result<Vec<EventLocationAssociation>> {
        Ok(self.store.event_locations(event)?)
    }
    pub fn add_event_dependency(&mut self, dependency: &StoryEventDependency) -> Result<()> {
        Ok(self.store.add_event_dependency(dependency)?)
    }
    pub fn list_event_dependencies(&self) -> Result<Vec<StoryEventDependency>> {
        Ok(self.store.list_event_dependencies()?)
    }
    pub fn update_event_dependency(&mut self, dependency: &StoryEventDependency) -> Result<()> {
        Ok(self.store.update_event_dependency(dependency)?)
    }
    pub fn remove_event_dependency(
        &mut self,
        predecessor: EventId,
        successor: EventId,
        kind: &str,
    ) -> Result<()> {
        Ok(self
            .store
            .remove_event_dependency(predecessor, successor, kind)?)
    }
    pub fn inspect_event_dependencies(
        &self,
    ) -> Result<Vec<(StoryEventDependency, story_analysis::InspectionResult)>> {
        let events = self.store.list_events()?;
        self.store
            .list_event_dependencies()
            .map(|dependencies| {
                dependencies
                    .into_iter()
                    .map(|dependency| {
                        let earlier = events
                            .iter()
                            .find(|event| event.id == dependency.predecessor);
                        let later = events.iter().find(|event| event.id == dependency.successor);
                        let comparison = earlier.zip(later).map(|(a, b)| a.end.compare(b.start));
                        let result = story_analysis::evaluate_event_precedence(
                            &dependency.predecessor.to_string(),
                            &dependency.successor.to_string(),
                            comparison,
                        );
                        (dependency, result)
                    })
                    .collect()
            })
            .map_err(Into::into)
    }
    pub fn add_location_incompatibility_rule(
        &mut self,
        rule: &LocationIncompatibilityRule,
    ) -> Result<()> {
        Ok(self.store.add_location_incompatibility_rule(rule)?)
    }
    pub fn list_location_incompatibility_rules(&self) -> Result<Vec<LocationIncompatibilityRule>> {
        Ok(self.store.list_location_incompatibility_rules()?)
    }
    pub fn update_location_incompatibility_rule(
        &mut self,
        rule: &LocationIncompatibilityRule,
    ) -> Result<()> {
        Ok(self.store.update_location_incompatibility_rule(rule)?)
    }
    pub fn remove_location_incompatibility_rule(&mut self, id: ContinuityRuleId) -> Result<()> {
        Ok(self.store.remove_location_incompatibility_rule(id)?)
    }
    pub fn inspect_location_incompatibilities(
        &self,
    ) -> Result<Vec<story_analysis::LocationRuleFinding>> {
        Ok(story_analysis::location_incompatibility_findings(
            &self.analytics_dataset()?,
            &self.store.list_location_incompatibility_rules()?,
        ))
    }
    pub fn create_passage_anchor(
        &mut self,
        scene: SceneId,
        start: u64,
        end: u64,
        quote: &str,
        prefix: &str,
        suffix: &str,
    ) -> Result<AnchorId> {
        Ok(self
            .store
            .create_anchor(scene, start, end, quote, prefix, suffix)?)
    }
    pub fn list_passage_anchors(
        &self,
        scene: SceneId,
    ) -> Result<Vec<story_storage::PassageAnchorRecord>> {
        Ok(self.store.list_scene_anchors(scene)?)
    }
    pub fn create_semantic_index_entry(
        &mut self,
        scene: SceneId,
        start: u64,
        end: u64,
        quote: &str,
        prefix: &str,
        suffix: &str,
        term: &str,
        subentry: Option<&str>,
        sort_as: Option<&str>,
        see: Option<&str>,
        see_also: Option<&str>,
    ) -> Result<IndexEntryId> {
        Ok(self.store.create_semantic_index_entry(
            scene, start, end, quote, prefix, suffix, term, subentry, sort_as, see, see_also,
        )?)
    }
    pub fn list_semantic_index_entries(
        &self,
    ) -> Result<Vec<story_storage::SemanticIndexEntryRecord>> {
        Ok(self.store.list_semantic_index_entries()?)
    }
    pub fn delete_semantic_index_entry(&mut self, id: IndexEntryId) -> Result<()> {
        Ok(self.store.delete_semantic_index_entry(id)?)
    }
    pub fn update_semantic_index_entry(
        &mut self,
        id: IndexEntryId,
        term: &str,
        subentry: Option<&str>,
        sort_as: Option<&str>,
        see: Option<&str>,
        see_also: Option<&str>,
    ) -> Result<()> {
        Ok(self
            .store
            .update_semantic_index_entry(id, term, subentry, sort_as, see, see_also)?)
    }
    pub fn reanchor_passage(
        &mut self,
        anchor: story_core::AnchorId,
        start: u64,
        end: u64,
    ) -> Result<()> {
        Ok(self.store.reanchor_passage(anchor, start, end)?)
    }
    pub fn create_story_link(&mut self, link: &StoryLink) -> Result<()> {
        Ok(self.store.create_story_link(link)?)
    }
    pub fn delete_story_link(&mut self, id: LinkId) -> Result<()> {
        Ok(self.store.delete_story_link(id)?)
    }
    pub fn create_research_item(
        &mut self,
        title: &str,
        body: &str,
        media_type: &str,
        source_path: Option<&str>,
        source_hash: Option<&str>,
    ) -> Result<ResearchId> {
        Ok(self
            .store
            .create_research_item(title, body, media_type, source_path, source_hash)?)
    }
    pub fn list_research_items(&self) -> Result<Vec<story_storage::ResearchSummary>> {
        Ok(self.store.list_research_items()?)
    }
    pub fn load_research_text(&self, id: ResearchId) -> Result<String> {
        Ok(self.store.load_research_text(id)?)
    }
    pub fn create_issue(&mut self, title: &str) -> Result<IssueId> {
        Ok(self.store.create_issue(title)?)
    }
    pub fn set_issue_status(&mut self, issue: IssueId, status: &str) -> Result<()> {
        Ok(self.store.set_issue_status(issue, status)?)
    }
    pub fn link_issue(&mut self, scene: SceneId, issue: IssueId) -> Result<()> {
        Ok(self.store.link_issue(scene, issue)?)
    }
    pub fn list_issues(&self) -> Result<Vec<story_storage::IssueSummary>> {
        Ok(self.store.list_issues()?)
    }
    pub fn list_issue_scenes(
        &self,
        issue: IssueId,
    ) -> Result<Vec<story_storage::IssueSceneSummary>> {
        Ok(self.store.list_issue_scenes(issue)?)
    }
    pub fn start_writing_challenge(
        &mut self,
        target_words: u32,
        duration_seconds: u32,
        mode: &str,
    ) -> Result<String> {
        Ok(self
            .store
            .start_writing_challenge(target_words, duration_seconds, mode)?)
    }
    pub fn finish_writing_challenge(
        &mut self,
        id: &str,
        words_written: u32,
        abandoned: bool,
    ) -> Result<()> {
        Ok(self
            .store
            .finish_writing_challenge(id, words_written, abandoned)?)
    }
    pub fn finish_writing_challenge_detailed(
        &mut self,
        id: &str,
        words_written: u32,
        words_deleted: u32,
        pauses_consumed: u32,
        outcome: &str,
    ) -> Result<()> {
        Ok(self.store.finish_writing_challenge_detailed(
            id,
            words_written,
            words_deleted,
            pauses_consumed,
            outcome,
        )?)
    }
    pub fn finish_writing_challenge_with_activity(
        &mut self,
        id: &str,
        words_written: u32,
        words_deleted: u32,
        pauses_consumed: u32,
        outcome: &str,
        scene_id: Option<SceneId>,
    ) -> Result<()> {
        Ok(self.store.finish_writing_challenge_with_activity(
            id,
            words_written,
            words_deleted,
            pauses_consumed,
            outcome,
            scene_id,
        )?)
    }
    pub fn list_writing_challenges(&self) -> Result<Vec<story_storage::WritingChallengeRecord>> {
        Ok(self.store.list_writing_challenges()?)
    }
    pub fn create_writing_goal(&mut self, goal: &story_storage::NewWritingGoal) -> Result<String> {
        Ok(self.store.create_writing_goal(goal)?)
    }
    pub fn update_writing_goal(
        &mut self,
        id: &str,
        title: &str,
        target_words: i64,
        baseline_words: i64,
        success_metric: &str,
    ) -> Result<()> {
        Ok(self.store.update_writing_goal(
            id,
            title,
            target_words,
            baseline_words,
            success_metric,
        )?)
    }
    pub fn archive_writing_goal(&mut self, id: &str) -> Result<()> {
        Ok(self.store.archive_writing_goal(id)?)
    }
    pub fn list_writing_goals(
        &self,
        include_archived: bool,
    ) -> Result<Vec<story_storage::WritingGoalRecord>> {
        Ok(self.store.list_writing_goals(include_archived)?)
    }
    pub fn record_writing_goal_event(
        &mut self,
        event: &story_storage::NewWritingGoalEvent,
    ) -> Result<String> {
        Ok(self.store.record_writing_goal_event(event)?)
    }
    pub fn record_writing_activity_for_goals(
        &mut self,
        activity: &story_storage::NewWritingActivity,
    ) -> Result<usize> {
        Ok(self.store.record_writing_activity_for_goals(activity)?)
    }
    pub fn list_writing_goal_events(
        &self,
        goal_id: &str,
    ) -> Result<Vec<story_storage::WritingGoalEventRecord>> {
        Ok(self.store.list_writing_goal_events(goal_id)?)
    }
    pub fn reconcile_writing_goal_event(
        &mut self,
        event_id: &str,
        expected_fingerprint: &str,
        corrected_raw_delta: i64,
        corrected_real_delta: i64,
        reason: &str,
    ) -> Result<String> {
        Ok(self.store.reconcile_writing_goal_event(
            event_id,
            expected_fingerprint,
            corrected_raw_delta,
            corrected_real_delta,
            reason,
        )?)
    }
    pub fn writing_goal_progress(
        &self,
        goal_id: &str,
        as_of_timestamp: i64,
    ) -> Result<Vec<story_storage::WritingGoalProgressPoint>> {
        Ok(self.store.writing_goal_progress(goal_id, as_of_timestamp)?)
    }
    pub fn recover_interrupted_writing_challenges(&mut self) -> Result<u64> {
        Ok(self.store.recover_interrupted_writing_challenges()?)
    }
    pub fn start_writing_session(
        &mut self,
        scene_id: Option<SceneId>,
        start_words: u32,
    ) -> Result<String> {
        Ok(self.store.start_writing_session(scene_id, start_words)?)
    }
    pub fn finish_writing_session(
        &mut self,
        id: &str,
        end_words: u32,
        abandoned: bool,
    ) -> Result<()> {
        Ok(self
            .store
            .finish_writing_session(id, end_words, abandoned)?)
    }
    pub fn list_writing_sessions(&self) -> Result<Vec<story_storage::WritingSessionRecord>> {
        Ok(self.store.list_writing_sessions()?)
    }
    pub fn list_characters(&self) -> Result<Vec<story_storage::CharacterSummary>> {
        Ok(self.store.list_characters()?)
    }
    pub fn search_character_ids(&self, query: &str) -> Result<Vec<CharacterId>> {
        Ok(self.store.search_character_ids(query)?)
    }
    pub fn character_relationships(
        &self,
        id: CharacterId,
    ) -> Result<Vec<story_core::CharacterRelationship>> {
        Ok(self.store.character_relationships(id)?)
    }
    pub fn set_character_relationship(
        &mut self,
        value: &story_core::CharacterRelationship,
    ) -> Result<()> {
        Ok(self.store.set_character_relationship(value)?)
    }
    pub fn delete_character_relationship(
        &mut self,
        source: CharacterId,
        target: CharacterId,
    ) -> Result<()> {
        Ok(self.store.delete_character_relationship(source, target)?)
    }
    pub fn delete_character(&mut self, id: CharacterId) -> Result<()> {
        Ok(self.store.delete_character(id)?)
    }
    pub fn list_locations(&self) -> Result<Vec<story_storage::LocationSummary>> {
        Ok(self.store.list_locations()?)
    }
    pub fn list_plotlines(&self) -> Result<Vec<story_storage::PlotlineSummary>> {
        Ok(self.store.list_plotlines()?)
    }
    pub fn list_events(&self) -> Result<Vec<story_storage::EventSummary>> {
        Ok(self.store.list_events()?)
    }
    pub fn import_reading_document(
        &mut self,
        document: &story_reading::ReferenceDocument,
        source: &str,
    ) -> Result<ReadingId> {
        Ok(self.store.import_reading_document(document, source)?)
    }
    pub fn set_reading_document_language(
        &mut self,
        id: ReadingId,
        language_code: Option<&str>,
    ) -> Result<()> {
        Ok(self
            .store
            .set_reading_document_language(id, language_code)?)
    }
    /// Applies a previously inspected manuscript staging object to a new project.
    /// Callers should import into a fresh destination so any failed write can
    /// be discarded without touching the source document.
    pub fn import_staged_manuscript(
        &mut self,
        staging: &story_import::ManuscriptStaging,
    ) -> Result<(ImportRunId, Vec<SceneId>)> {
        let source_type = match &staging.source_type {
            story_import::SourceType::Scrivener => "scrivener",
            story_import::SourceType::PlainText => "plain-text",
            story_import::SourceType::Markdown => "markdown",
            story_import::SourceType::Org => "org",
            story_import::SourceType::Docx => "docx",
            story_import::SourceType::Rtf => "rtf",
            story_import::SourceType::Odt => "odt",
            story_import::SourceType::Html => "html",
            story_import::SourceType::Epub => "epub",
            _ => {
                return Err(AppError::Domain(
                    "unsupported manuscript import source type".into(),
                ));
            }
        };
        let project_language = self.get_project()?.language_code;
        let unicode_policy = self.unicode_hygiene_policy()?;
        let effective_unicode_policy = unicode_policy.policy_for_language(Some(&project_language));
        let run = ImportRunId::new();
        self.store.record_import_run(
            run,
            source_type,
            &staging.source_path,
            &staging.source_fingerprint,
        )?;
        let mut imported = Vec::new();
        let mut unsupported = staging.unsupported.clone();
        let mut unicode_findings = 0usize;
        let mut unicode_normalised = 0usize;
        let mut chapter_position = self
            .list_structural_nodes()?
            .iter()
            .filter(|node| node.parent_id.is_none())
            .count() as u32;
        let mut current_chapter = None;
        let mut scene_position = 0u32;
        for (position, unit) in staging.units.iter().enumerate() {
            let nested_org_heading = source_type == "org"
                && unit
                    .heading_level
                    .is_some_and(|heading_level| heading_level >= 2);
            let chapter = if nested_org_heading {
                if current_chapter.is_none() {
                    let chapter = self.create_chapter(None, "Imported Text", chapter_position)?;
                    chapter_position = chapter_position
                        .checked_add(1)
                        .ok_or_else(|| AppError::Domain("chapter position overflow".into()))?;
                    current_chapter = Some(chapter);
                    scene_position = 0;
                }
                current_chapter.ok_or_else(|| {
                    AppError::Domain("Org heading could not be assigned to a chapter".into())
                })?
            } else {
                let chapter_title = if source_type == "org" && unit.heading_level == Some(1) {
                    unit.title.clone()
                } else {
                    format!("Chapter {}", position + 1)
                };
                let chapter = self.create_chapter(None, &chapter_title, chapter_position)?;
                chapter_position = chapter_position
                    .checked_add(1)
                    .ok_or_else(|| AppError::Domain("chapter position overflow".into()))?;
                current_chapter = Some(chapter);
                scene_position = 0;
                chapter
            };
            let scene_title = if source_type == "org" && unit.heading_level == Some(1) {
                format!("{} — opening", unit.title)
            } else {
                unit.title.clone()
            };
            let scene = self.create_scene(chapter, &scene_title, scene_position)?;
            scene_position = scene_position
                .checked_add(1)
                .ok_or_else(|| AppError::Domain("scene position overflow".into()))?;
            let (_, current_hash) = self.load_scene_text(scene)?;
            let unicode = story_core::unicode_hygiene::apply_input_policy(
                &unit.body_markdown,
                Some(&project_language),
                effective_unicode_policy,
            )
            .map_err(AppError::Domain)?;
            unicode_findings = unicode_findings.saturating_add(unicode.findings.len());
            unicode_normalised = unicode_normalised.saturating_add(unicode.normalised_count);
            self.save_scene_text(scene, Some(&current_hash), &unicode.text)?;
            let source_item = SourceItemId::new();
            let source_fingerprint = format!("{:x}", Sha256::digest(unit.body_markdown.as_bytes()));
            let raw_fields =
                serde_json::to_string(unit).map_err(|error| AppError::Domain(error.to_string()))?;
            self.store
                .record_source_item(story_storage::ImportSourceItemRecord {
                    id: source_item,
                    run,
                    source_document_id: &unit.source_document_id,
                    source_sheet: None,
                    source_row: Some(position as u32 + 1),
                    fingerprint: &source_fingerprint,
                    inventory_type: "manuscript-unit",
                    raw_fields: &raw_fields,
                })?;
            for (source_field, destination_field) in
                [("title", "title"), ("body_markdown", "manuscript-text")]
            {
                self.store
                    .record_provenance(story_storage::EntityProvenanceRecord {
                        id: ProvenanceId::new(),
                        source_item,
                        destination_type: "scene",
                        destination_id: &scene.to_string(),
                        source_field: Some(source_field),
                        destination_field: Some(destination_field),
                        mapping: "manuscript-import-v1",
                    })?;
            }
            unsupported.extend(unit.unsupported.iter().cloned());
            imported.push(scene);
        }
        unsupported.sort();
        unsupported.dedup();
        let status = if unsupported.is_empty() && staging.warnings.is_empty() {
            "completed"
        } else {
            "incomplete"
        };
        let mut warnings = staging.warnings.clone();
        if let Some(feedback) = import_unicode_feedback(
            effective_unicode_policy,
            unicode_findings,
            unicode_normalised,
        ) {
            warnings.push(feedback);
        }
        self.store.finish_import_run(
            run,
            status,
            &serde_json::to_string(&warnings)
                .map_err(|error| AppError::Domain(error.to_string()))?,
            &serde_json::to_string(&unsupported)
                .map_err(|error| AppError::Domain(error.to_string()))?,
        )?;
        Ok((run, imported))
    }

    /// Maps a read-only Ranperen workbook inventory into a fresh WIDE project.
    /// The CLI caller must use an isolated staging project and publish it only
    /// after this operation and project validation both succeed.
    pub fn import_ranperen_workbook(
        &mut self,
        workbook: &story_import::RanperenWorkbook,
    ) -> Result<RanperenImportResult> {
        use story_core::{CustomFieldOwner, CustomFieldOwnerKind, FieldType, FieldValue};
        use story_storage::OutlineParent;

        let inventory = workbook.to_import_inventory();
        inventory
            .validate()
            .map_err(|error| AppError::Domain(error.to_string()))?;
        if !self.list_structural_nodes()?.is_empty()
            || !self.list_scenes(false)?.is_empty()
            || !self.list_characters()?.is_empty()
            || !self.list_plotlines()?.is_empty()
            || !self.list_locations()?.is_empty()
        {
            return Err(AppError::Domain(
                "Ranperen import requires a fresh, empty WIDE project".into(),
            ));
        }
        let source_path = PathBuf::from(&workbook.source_identifier);
        let current = story_import::inspect_ranperen_workbook(&source_path)
            .map_err(|error| AppError::Domain(error.to_string()))?;
        if current.source_fingerprint != workbook.source_fingerprint {
            return Err(AppError::Domain(
                "Ranperen workbook changed after inspection; inspect it again before import".into(),
            ));
        }
        let source_bytes = fs::read(&source_path).map_err(|error| {
            AppError::Domain(format!(
                "read Ranperen source workbook {}: {error}",
                source_path.display()
            ))
        })?;
        if format!("{:x}", Sha256::digest(&source_bytes)) != workbook.source_fingerprint {
            return Err(AppError::Domain(
                "Ranperen workbook changed while it was being copied; inspect it again before import"
                    .into(),
            ));
        }
        let run = ImportRunId::new();
        self.store.record_import_run(
            run,
            "ranperen",
            &workbook.source_identifier,
            &workbook.source_fingerprint,
        )?;

        let mut warnings = inventory.warnings.clone();
        let mut unsupported = workbook.unsupported.clone();
        let mut destinations = BTreeMap::<String, Vec<(String, String, String)>>::new();
        let rows = &inventory.items;
        let arc_rows = rows
            .iter()
            .filter(|item| {
                item.item_type == "story-planning-row"
                    && item
                        .source_sheet
                        .as_deref()
                        .is_some_and(|sheet| sheet.eq_ignore_ascii_case("Arc"))
            })
            .collect::<Vec<_>>();
        let general_rows = rows
            .iter()
            .filter(|item| {
                item.item_type == "spreadsheet-row"
                    && item
                        .source_sheet
                        .as_deref()
                        .is_some_and(|sheet| sheet.eq_ignore_ascii_case("General"))
            })
            .collect::<Vec<_>>();

        let mut plot_names = Vec::<String>::new();
        let mut location_names = Vec::<String>::new();
        let add_unique = |target: &mut Vec<String>, value: &str| {
            for name in ranperen_list(value) {
                let key = ranperen_entity_key(&name);
                if !key.is_empty()
                    && !target
                        .iter()
                        .any(|existing| ranperen_entity_key(existing) == key)
                {
                    target.push(name);
                }
            }
        };
        for item in &arc_rows {
            if let Some(value) =
                ranperen_field(item, &["Plot / Sub-Plot", "Plot/Sub-Plot", "Plotline"])
            {
                add_unique(&mut plot_names, value);
            }
            for field in ["Start", "Finish"] {
                if let Some(value) = ranperen_field(item, &[field]) {
                    add_unique(&mut location_names, value);
                }
            }
        }
        for item in &general_rows {
            if let Some(value) = ranperen_field(
                item,
                &[
                    "Plot or Sub-Plots",
                    "Plot/Sub-Plots",
                    "Plot / Sub-Plots",
                    "Plot or Subplots",
                ],
            ) {
                add_unique(&mut plot_names, value);
            }
            if let Some(value) = ranperen_field(item, &["Settings"]) {
                add_unique(&mut location_names, value);
            }
        }

        let mut plot_ids = BTreeMap::<String, PlotlineId>::new();
        for name in &plot_names {
            let id = self.create_plotline(name)?;
            plot_ids.insert(ranperen_entity_key(name), id);
        }
        let mut location_ids = BTreeMap::<String, LocationId>::new();
        for name in &location_names {
            let id = self.create_location(name)?;
            location_ids.insert(ranperen_entity_key(name), id);
        }

        let character_extra_fields = [
            "Source Plot or Sub-Plots",
            "Source Acts",
            "Source Settings",
            "Source Status",
        ]
        .into_iter()
        .map(|name| {
            let definition = CustomFieldDefinition {
                id: FieldId::new(),
                name: name.into(),
                field_type: FieldType::LongText,
                required: false,
                default_value: None,
                enum_values: Vec::new(),
                reference_kind: None,
            };
            self.define_custom_field_for_owners(&definition, &[CustomFieldOwnerKind::Character])?;
            Ok::<_, AppError>((name, definition.id))
        })
        .collect::<Result<BTreeMap<_, _>>>()?;

        let scene_extra_names = [
            "Source Scene Number",
            "Source Plot Point Count",
            "Source Story Point Count",
            "Source Conflict Type",
            "Source Items",
        ];
        let mut scene_extra_fields = BTreeMap::new();
        for name in scene_extra_names {
            let definition = CustomFieldDefinition {
                id: FieldId::new(),
                name: name.into(),
                field_type: FieldType::LongText,
                required: false,
                default_value: None,
                enum_values: Vec::new(),
                reference_kind: None,
            };
            self.define_custom_field_for_owners(&definition, &[CustomFieldOwnerKind::Scene])?;
            scene_extra_fields.insert(name, definition.id);
        }

        let mut character_ids = BTreeMap::<String, CharacterId>::new();
        for item in &general_rows {
            let Some(name) = ranperen_field(item, &["Full Name", "Name"]) else {
                continue;
            };
            let id = self.create_character(name)?;
            let mut character = self.get_character(id)?;
            character.full_name = name.to_owned();
            character.preferred_name = ranperen_field(item, &["Nickname", "Preferred Name"])
                .unwrap_or(name)
                .to_owned();
            character.aliases = ranperen_field(item, &["Alias", "Aliases"])
                .map(ranperen_list)
                .unwrap_or_default();
            character.goals = ranperen_field(item, &["Goal", "Goals"])
                .unwrap_or_default()
                .to_owned();
            character.description = ranperen_field(item, &["Description", "Physical Description"])
                .unwrap_or_default()
                .to_owned();
            character.status = ranperen_field(item, &["Status"])
                .unwrap_or("imported")
                .to_owned();
            character.primary_plotline_id =
                ranperen_field(item, &["Plot or Sub-Plots", "Plot/Sub-Plots"])
                    .and_then(|value| ranperen_list(value).first().cloned())
                    .and_then(|name| plot_ids.get(&ranperen_entity_key(&name)).copied());
            self.update_character(&character)?;
            for name in std::iter::once(character.full_name.as_str())
                .chain(std::iter::once(character.preferred_name.as_str()))
                .chain(character.aliases.iter().map(String::as_str))
            {
                character_ids.insert(ranperen_entity_key(name), id);
            }
            for (field_name, source_names) in [
                ("Source Plot or Sub-Plots", &["Plot or Sub-Plots"][..]),
                ("Source Acts", &["Acts"][..]),
                ("Source Settings", &["Settings"][..]),
                ("Source Status", &["Status"][..]),
            ] {
                if let Some(value) = ranperen_field(item, source_names) {
                    self.set_custom_field_for_owner(
                        CustomFieldOwner::Character(id),
                        character_extra_fields[field_name],
                        &FieldValue::Text(value.to_owned()),
                    )?;
                }
            }
            destinations
                .entry(item.source_document_id.clone())
                .or_default()
                .push(("character".into(), id.to_string(), "general-profile".into()));
        }

        // A scene may name a participant not repeated in General. Create the
        // minimal named dossier so the relationship is visible and editable.
        for item in &arc_rows {
            for field in ["Major", "Minor", "Off Camera", "POV"] {
                if let Some(value) = ranperen_field(item, &[field]) {
                    let mentions_known =
                        !ranperen_character_mentions(value, &character_ids).is_empty();
                    let explicitly_separated = value.contains(['\n', '\r', ';']);
                    if mentions_known && !explicitly_separated {
                        // A whitespace-joined string can contain several known
                        // full names (for example, "Ada Lovelace Grace Hopper")
                        // and cannot safely be split into an unknown additional
                        // name. Keep matching known names below during scene
                        // association, but do not create a combined duplicate.
                        continue;
                    }
                    for name in ranperen_list(value) {
                        let key = ranperen_entity_key(&name);
                        if !key.is_empty() && !character_ids.contains_key(&key) {
                            let id = self.create_character(&name)?;
                            character_ids.insert(key, id);
                            warnings.push(format!(
                                "scene source row {} field '{field}' names '{name}', which is absent from General; a name-only dossier was created",
                                item.source_row.unwrap_or_default(),
                            ));
                        }
                    }
                }
            }
        }

        let mut sections = 0usize;
        let mut chapters = 0usize;
        let mut scenes = Vec::new();
        let mut root_position = 0u32;
        let mut root_node_position = 0u32;
        let mut chapter_positions = HashMap::<Option<NodeId>, u32>::new();
        let mut section_scene_positions = HashMap::<NodeId, u32>::new();
        let mut chapter_scene_positions = HashMap::<NodeId, u32>::new();
        let mut active_act = None::<String>;
        let mut active_section = None::<NodeId>;
        let mut active_chapter = None::<NodeId>;
        let mut active_chapter_title = None::<String>;
        for item in &arc_rows {
            let act = ranperen_field(item, &["Act"])
                .map(str::trim)
                .filter(|value| !value.is_empty());
            if act != active_act.as_deref() {
                active_section = if let Some(title) = act {
                    let id = self.create_structural_node(
                        None,
                        NodeKind::Section,
                        title,
                        root_node_position,
                    )?;
                    root_node_position = root_node_position.saturating_add(1);
                    sections += 1;
                    Some(id)
                } else {
                    None
                };
                active_act = act.map(str::to_owned);
                active_chapter = None;
                active_chapter_title = None;
            }
            let chapter_title = ranperen_field(item, &["Chapter"])
                .map(str::trim)
                .filter(|value| !value.is_empty());
            if chapter_title != active_chapter_title.as_deref() {
                active_chapter = if let Some(title) = chapter_title {
                    let parent = active_section;
                    let position = chapter_positions.entry(parent).or_default();
                    let chapter_position = *position;
                    *position = position.saturating_add(1);
                    let id = self.create_chapter(parent, title, chapter_position)?;
                    chapters += 1;
                    if parent.is_none() {
                        root_node_position = root_node_position.saturating_add(1);
                    }
                    Some(id)
                } else {
                    None
                };
                active_chapter_title = chapter_title.map(str::to_owned);
            }
            let title = ranperen_field(item, &["Scene Description", "Scene Title", "Title"])
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_owned)
                .unwrap_or_else(|| {
                    format!("Scene {}", ranperen_field(item, &["Scene"]).unwrap_or("?"))
                });
            let parent = active_chapter.or(active_section);
            let position = if let Some(chapter) = active_chapter {
                let value = chapter_scene_positions.entry(chapter).or_default();
                let position = *value;
                *value = value.saturating_add(1);
                position
            } else if let Some(section) = active_section {
                let value = section_scene_positions.entry(section).or_default();
                let position = *value;
                *value = value.saturating_add(1);
                position
            } else {
                let position = root_position;
                root_position = root_position.saturating_add(1);
                position
            };
            let outline_parent = parent
                .map(OutlineParent::Structural)
                .unwrap_or(OutlineParent::Book);
            let scene = self
                .create_scenes_batch_at_outline_parent(Some((outline_parent, position)), &[title])?
                .into_iter()
                .next()
                .ok_or_else(|| AppError::Domain("Ranperen import created no Scene".into()))?;
            scenes.push(scene);

            let mut metadata = self.get_scene_metadata(scene)?;
            metadata.synopsis = ranperen_field(item, &["Scene Description", "Description"])
                .unwrap_or_default()
                .to_owned();
            metadata.purpose = ranperen_field(item, &["Purpose"])
                .unwrap_or_default()
                .to_owned();
            let status = ranperen_field(item, &["Status"])
                .unwrap_or_default()
                .to_ascii_lowercase();
            metadata.status = match status.as_str() {
                "idea" | "planned" => SceneStatus::Idea,
                "outlined" | "outline" => SceneStatus::Outlined,
                "drafting" | "draft" => SceneStatus::Drafting,
                "drafted" | "draft complete" | "draft_complete" => SceneStatus::DraftComplete,
                "revised" | "revising" => SceneStatus::Revising,
                "complete" | "finished" => SceneStatus::Complete,
                _ => SceneStatus::Imported,
            };
            metadata.goal = [
                ranperen_field(item, &["Plot Conflict"]),
                ranperen_field(item, &["Personal Conflict"]),
            ]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join("\n");
            metadata.outcome = [
                ranperen_field(item, &["Climax"]),
                ranperen_field(item, &["Follow-up", "Follow up"]),
            ]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join("\n");
            metadata.start_time = ranperen_story_time(
                ranperen_field(item, &["Start Day"]),
                ranperen_field(item, &["Start Time"]),
            )
            .unwrap_or_else(StoryTime::unknown);
            metadata.end_time = ranperen_story_time(
                ranperen_field(item, &["Finish Day", "End Day"]),
                ranperen_field(item, &["Finish Time", "End Time"]),
            )
            .unwrap_or_else(StoryTime::unknown);
            metadata.pov_character = ranperen_field(item, &["POV"])
                .and_then(|name| character_ids.get(&ranperen_entity_key(name)).copied());
            metadata.start_location = ranperen_field(item, &["Start"])
                .and_then(|name| location_ids.get(&ranperen_entity_key(name)).copied());
            metadata.end_location = ranperen_field(item, &["Finish"])
                .and_then(|name| location_ids.get(&ranperen_entity_key(name)).copied());
            self.update_scene_metadata(&metadata)?;

            let mut participant_roles = HashMap::<CharacterId, ParticipationRole>::new();
            for (field, role) in [
                ("Major", ParticipationRole::Major),
                ("Minor", ParticipationRole::Minor),
                ("Off Camera", ParticipationRole::OffCamera),
                ("POV", ParticipationRole::Pov),
            ] {
                if let Some(value) = ranperen_field(item, &[field]) {
                    for id in ranperen_character_mentions(value, &character_ids) {
                        participant_roles.insert(id, role);
                    }
                }
            }
            let participants = participant_roles.into_iter().collect::<Vec<_>>();
            if !participants.is_empty() {
                self.set_scene_characters(scene, &participants)?;
            }
            if let Some(value) =
                ranperen_field(item, &["Plot / Sub-Plot", "Plot/Sub-Plot", "Plotline"])
            {
                let plots = ranperen_list(value)
                    .iter()
                    .filter_map(|name| plot_ids.get(&ranperen_entity_key(name)).copied())
                    .map(|plotline_id| ScenePlotline {
                        plotline_id,
                        role: "source".into(),
                        share_basis_points: None,
                    })
                    .collect::<Vec<_>>();
                if !plots.is_empty() {
                    self.set_scene_plotlines(scene, &plots, WordAttributionPolicy::EqualShare)?;
                }
            }
            for (field_name, source_names) in [
                ("Source Scene Number", &["Scene"][..]),
                ("Source Plot Point Count", &["No. Plot Point (*2)"][..]),
                ("Source Story Point Count", &["No. Story Points (*1)"][..]),
                (
                    "Source Conflict Type",
                    &[
                        "Conflict Type: Internal/External",
                        "Conflict / Conflict Type",
                        "Conflict",
                    ][..],
                ),
                ("Source Items", &["Items"][..]),
            ] {
                if let Some(value) = ranperen_field(item, source_names) {
                    self.set_custom_field_for_owner(
                        CustomFieldOwner::Scene(scene),
                        scene_extra_fields[field_name],
                        &FieldValue::Text(value.to_owned()),
                    )?;
                }
            }
            destinations
                .entry(item.source_document_id.clone())
                .or_default()
                .push(("scene".into(), scene.to_string(), "arc-row".into()));
            if let Some(section) = active_section
                && active_chapter.is_none()
            {
                destinations
                    .entry(item.source_document_id.clone())
                    .or_default()
                    .push((
                        "structural_node".into(),
                        section.to_string(),
                        "act-section".into(),
                    ));
            }
            if let Some(chapter) = active_chapter {
                destinations
                    .entry(item.source_document_id.clone())
                    .or_default()
                    .push((
                        "structural_node".into(),
                        chapter.to_string(),
                        "chapter".into(),
                    ));
            }
        }

        // Retain every inventoried workbook row as a readable Research
        // reference as well as structured source-row provenance. This keeps
        // notes, issue rows and chart data available without pretending that
        // Store a readable row inventory plus an exact copy of the original
        // workbook so embedded charts and workbook-only metadata remain
        // available to the author.
        let text = rows
            .iter()
            .map(|item| {
                let fields = item
                    .fields
                    .iter()
                    .map(|(name, value)| format!("{name}: {value}"))
                    .collect::<Vec<_>>()
                    .join("\n");
                format!(
                    "## {} · row {}\n{}",
                    item.source_sheet.as_deref().unwrap_or("Source"),
                    item.source_row.unwrap_or_default(),
                    fields
                )
            })
            .collect::<Vec<_>>()
            .join("\n\n");
        let media_type = match source_path
            .extension()
            .and_then(|extension| extension.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase()
            .as_str()
        {
            "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            "ods" => "application/vnd.oasis.opendocument.spreadsheet",
            extension => {
                return Err(AppError::Domain(format!(
                    "unsupported Ranperen workbook extension '{extension}'"
                )));
            }
        };
        let extracted_bytes = text.as_bytes().to_vec();
        let reference = story_reading::ReferenceDocument {
            title: format!(
                "Ranperen source workbook · {}",
                source_path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or("spreadsheet")
            ),
            media_type: "text/plain".into(),
            sha256: format!("{:x}", Sha256::digest(&extracted_bytes)),
            source_bytes: extracted_bytes,
            extracted_text: text,
            language_code: None,
            original_source: Some(story_reading::OriginalSource {
                media_type: media_type.into(),
                source_bytes,
                sha256: workbook.source_fingerprint.clone(),
            }),
        };
        self.import_reading_document(
            &reference,
            &format!("ranperen:{}", workbook.source_fingerprint),
        )?;

        for item in rows {
            let raw_fields =
                serde_json::to_string(item).map_err(|error| AppError::Domain(error.to_string()))?;
            let fingerprint = format!("{:x}", Sha256::digest(raw_fields.as_bytes()));
            let source_item = SourceItemId::new();
            self.store
                .record_source_item(story_storage::ImportSourceItemRecord {
                    id: source_item,
                    run,
                    source_document_id: &item.source_document_id,
                    source_sheet: item.source_sheet.as_deref(),
                    source_row: item.source_row,
                    fingerprint: &fingerprint,
                    inventory_type: &item.item_type,
                    raw_fields: &raw_fields,
                })?;
            if let Some(mapped) = destinations.get(&item.source_document_id) {
                for (kind, id, field) in mapped {
                    self.store
                        .record_provenance(story_storage::EntityProvenanceRecord {
                            id: ProvenanceId::new(),
                            source_item,
                            destination_type: kind,
                            destination_id: id,
                            source_field: None,
                            destination_field: Some(field),
                            mapping: "ranperen-structural-v1",
                        })?;
                }
            }
        }
        if workbook
            .sheets
            .iter()
            .any(|sheet| sheet.name.eq_ignore_ascii_case("Chart Data"))
        {
            warnings.push("source chart data is retained in import provenance and the readable source reference; WIDE analytics should be regenerated from imported entities".into());
        }
        warnings.sort();
        warnings.dedup();
        unsupported.sort();
        unsupported.dedup();
        let status = if warnings.is_empty() && unsupported.is_empty() {
            "completed"
        } else {
            "incomplete"
        };
        self.store.finish_import_run(
            run,
            status,
            &serde_json::to_string(&warnings)
                .map_err(|error| AppError::Domain(error.to_string()))?,
            &serde_json::to_string(&unsupported)
                .map_err(|error| AppError::Domain(error.to_string()))?,
        )?;
        Ok(RanperenImportResult {
            run_id: run,
            status: status.into(),
            sections,
            chapters,
            scenes,
            characters: character_ids
                .values()
                .copied()
                .collect::<BTreeSet<_>>()
                .len(),
            plotlines: plot_ids.len(),
            locations: location_ids.len(),
            source_rows: rows.len(),
            warnings,
            unsupported,
        })
    }

    /// Imports a previously inventoried Scrivener binder using explicit
    /// preview decisions. This does not imply format compatibility: callers
    /// must validate a real source fixture before presenting the operation as
    /// supported. The destination must be a fresh project.
    pub fn import_scrivener_inventory(
        &mut self,
        inventory: &story_import::ScrivenerProjectInventory,
        plan: &story_import::ScrivenerImportPlan,
        mode: story_import::ScrivenerImportMode,
    ) -> Result<(ImportRunId, Vec<SceneId>)> {
        use story_import::ScrivenerDestinationKind as Target;

        inventory
            .validate()
            .map_err(|error| AppError::Domain(error.to_string()))?;
        plan.validate_for_import(inventory)
            .map_err(|error| AppError::Domain(error.to_string()))?;
        let preview = plan
            .preview(inventory)
            .map_err(|error| AppError::Domain(error.to_string()))?;
        let project_language = self.get_project()?.language_code;
        let unicode_policy = self.unicode_hygiene_policy()?;
        let effective_unicode_policy = unicode_policy.policy_for_language(Some(&project_language));
        let decisions = plan
            .decisions
            .iter()
            .map(|decision| (decision.source_document_id.as_str(), decision))
            .collect::<std::collections::BTreeMap<_, _>>();
        for item in &inventory.items {
            let decision = decisions
                .get(item.source_document_id.as_str())
                .ok_or_else(|| AppError::Domain("Scrivener import plan is incomplete".into()))?;
            if let Some(parent) = item.parent_source_id.as_deref() {
                let parent_decision = decisions.get(parent).ok_or_else(|| {
                    AppError::Domain(format!("missing mapping for binder parent {parent}"))
                })?;
                if parent_decision.destination_kind == Target::Skip
                    && decision.destination_kind != Target::Skip
                {
                    return Err(AppError::Domain(format!(
                        "binder item {} is selected under a skipped parent",
                        item.source_document_id
                    )));
                }
            }
        }

        let run = ImportRunId::new();
        let mut provenance_source = inventory.source_path.clone();
        if mode == story_import::ScrivenerImportMode::Both {
            let source = Path::new(&inventory.source_path);
            let current_source = story_import::inspect_scrivener_project(source)
                .map_err(|error| AppError::Domain(error.to_string()))?;
            if current_source.source_fingerprint != inventory.source_fingerprint {
                return Err(AppError::Domain(
                    "Scrivener source changed after preview; inspect it again before importing"
                        .into(),
                ));
            }
            let snapshot = self
                .project_root()
                .join("research/imported_sources")
                .join(format!("{run}.scriv"));
            copy_scrivener_source_tree(source, &snapshot)?;
            let copied = story_import::inspect_scrivener_project(&snapshot)
                .map_err(|error| AppError::Domain(error.to_string()))?;
            if copied.source_fingerprint != inventory.source_fingerprint {
                let _ = fs::remove_dir_all(&snapshot);
                return Err(AppError::Domain(
                    "Scrivener source snapshot failed fingerprint verification".into(),
                ));
            }
            provenance_source = format!("research/imported_sources/{run}.scriv");
        }
        self.store.record_import_run(
            run,
            "scrivener",
            &provenance_source,
            &inventory.source_fingerprint,
        )?;
        let mut outline_parents =
            std::collections::BTreeMap::<String, story_storage::OutlineParent>::new();
        let mut outline_positions =
            std::collections::HashMap::<story_storage::OutlineParent, u32>::new();
        let mut front_matter_position = 0u32;
        let mut back_matter_position = 0u32;
        let mut imported_scenes = Vec::new();
        // Keep source-to-destination identities while importing. Compile
        // profiles are assembled from these stable entities after the full
        // binder has been mapped; they never infer identity from titles.
        let mut publication_entities = ScrivenerPublicationEntities::new();
        let mut unsupported = preview.unsupported.clone();
        let mut unicode_findings = 0usize;
        let mut unicode_normalised = 0usize;

        for item in &inventory.items {
            let decision = decisions[item.source_document_id.as_str()];
            let title = decision
                .title_override
                .as_deref()
                .unwrap_or(item.title.as_str());
            let mut destinations = Vec::new();
            let destination_kind = if decision.include_in_import {
                decision.destination_kind
            } else {
                Target::Skip
            };
            match destination_kind {
                Target::Skip => {}
                Target::Unmapped => unreachable!("preview rejected unresolved mappings"),
                Target::Section => {
                    let parent = match item.parent_source_id.as_deref() {
                        None => story_storage::OutlineParent::Book,
                        Some(source_parent) => {
                            *outline_parents.get(source_parent).ok_or_else(|| {
                                AppError::Domain(format!(
                                    "section {} must be nested under a mapped outline item",
                                    item.source_document_id
                                ))
                            })?
                        }
                    };
                    let position = match outline_positions.get(&parent) {
                        Some(position) => *position,
                        None => self.store.next_outline_item_position(parent)?,
                    };
                    outline_positions.insert(
                        parent,
                        position.checked_add(1).ok_or_else(|| {
                            AppError::Domain("outline ordering position overflow".into())
                        })?,
                    );
                    let node = self
                        .create_structural_nodes_batch_under_outline(
                            parent,
                            NodeKind::Section,
                            &[title.to_owned()],
                            position,
                        )?
                        .into_iter()
                        .next()
                        .ok_or_else(|| {
                            AppError::Domain("Section import did not create an outline item".into())
                        })?;
                    outline_parents.insert(
                        item.source_document_id.clone(),
                        story_storage::OutlineParent::Structural(node),
                    );
                    destinations.push(("structural_node", node.to_string(), "section"));
                    if let Some(text) = item.content_markdown.as_deref()
                        && !text.is_empty()
                    {
                        let text = self.materialize_scrivener_assets(item)?;
                        let unicode = story_core::unicode_hygiene::apply_input_policy(
                            &text,
                            Some(&project_language),
                            effective_unicode_policy,
                        )
                        .map_err(AppError::Domain)?;
                        unicode_findings = unicode_findings.saturating_add(unicode.findings.len());
                        unicode_normalised =
                            unicode_normalised.saturating_add(unicode.normalised_count);
                        let unit = self.create_content_unit(
                            ContentUnitKind::SectionBody,
                            title,
                            Some(node),
                            0,
                            None,
                        )?;
                        let (_, expected) = self.load_content_unit_text(unit)?;
                        self.save_content_unit_text(unit, Some(&expected), &unicode.text)?;
                        if item.include_in_compile == Some(false) {
                            self.set_content_unit_included(unit, false)?;
                        }
                        publication_entities
                            .entry(item.source_document_id.clone())
                            .or_default()
                            .push((None, Some(unit)));
                        destinations.push(("content_unit", unit.to_string(), "content_markdown"));
                    }
                }
                Target::Chapter => {
                    let parent = match item.parent_source_id.as_deref() {
                        None => story_storage::OutlineParent::Book,
                        Some(source_parent) => {
                            *outline_parents.get(source_parent).ok_or_else(|| {
                                AppError::Domain(format!(
                                    "chapter {} must be nested under a mapped outline item",
                                    item.source_document_id
                                ))
                            })?
                        }
                    };
                    let position = match outline_positions.get(&parent) {
                        Some(position) => *position,
                        None => self.store.next_outline_item_position(parent)?,
                    };
                    outline_positions.insert(
                        parent,
                        position.checked_add(1).ok_or_else(|| {
                            AppError::Domain("outline ordering position overflow".into())
                        })?,
                    );
                    let node = self
                        .create_structural_nodes_batch_under_outline(
                            parent,
                            NodeKind::Chapter,
                            &[title.to_owned()],
                            position,
                        )?
                        .into_iter()
                        .next()
                        .ok_or_else(|| {
                            AppError::Domain("Chapter import did not create an outline item".into())
                        })?;
                    outline_parents.insert(
                        item.source_document_id.clone(),
                        story_storage::OutlineParent::Structural(node),
                    );
                    if let Some(text) = item.content_markdown.as_deref()
                        && !text.is_empty()
                    {
                        let text = self.materialize_scrivener_assets(item)?;
                        let unicode = story_core::unicode_hygiene::apply_input_policy(
                            &text,
                            Some(&project_language),
                            effective_unicode_policy,
                        )
                        .map_err(AppError::Domain)?;
                        unicode_findings = unicode_findings.saturating_add(unicode.findings.len());
                        unicode_normalised =
                            unicode_normalised.saturating_add(unicode.normalised_count);
                        let unit = self.create_content_unit(
                            ContentUnitKind::ChapterBody,
                            title,
                            Some(node),
                            0,
                            None,
                        )?;
                        let (_, expected) = self.load_content_unit_text(unit)?;
                        self.save_content_unit_text(unit, Some(&expected), &unicode.text)?;
                        if item.include_in_compile == Some(false) {
                            self.set_content_unit_included(unit, false)?;
                        }
                        publication_entities
                            .entry(item.source_document_id.clone())
                            .or_default()
                            .push((None, Some(unit)));
                        destinations.push(("content_unit", unit.to_string(), "content_markdown"));
                    }
                    destinations.push(("structural_node", node.to_string(), "chapter"));
                }
                Target::Scene => {
                    let parent = match item.parent_source_id.as_deref() {
                        None => story_storage::OutlineParent::Book,
                        Some(source_parent) => {
                            *outline_parents.get(source_parent).ok_or_else(|| {
                                AppError::Domain(format!(
                                    "scene {} must have an explicitly mapped outline parent",
                                    item.source_document_id
                                ))
                            })?
                        }
                    };
                    let position = match outline_positions.get(&parent) {
                        Some(position) => *position,
                        None => self.store.next_outline_item_position(parent)?,
                    };
                    outline_positions.insert(
                        parent,
                        position.checked_add(1).ok_or_else(|| {
                            AppError::Domain("outline ordering position overflow".into())
                        })?,
                    );
                    let scene = self
                        .create_scenes_batch_at_outline_parent(
                            Some((parent, position)),
                            &[title.to_owned()],
                        )?
                        .into_iter()
                        .next()
                        .ok_or_else(|| {
                            AppError::Domain("Scene import did not create an outline item".into())
                        })?;
                    outline_parents.insert(
                        item.source_document_id.clone(),
                        story_storage::OutlineParent::Scene(scene),
                    );
                    if item.include_in_compile == Some(false) {
                        // Scrivener compile exclusion is not a request to drop
                        // the binder item from the imported project. Keep its
                        // identity and prose available for later editing.
                        self.set_scene_included(scene, false)?;
                    }
                    let mut metadata = self.get_scene(scene)?.scene;
                    metadata.synopsis = item.synopsis.clone().unwrap_or_default();
                    metadata.status = scrivener_scene_status(inventory, item);
                    self.update_scene_metadata(&metadata)?;
                    if item.content_markdown.is_some() {
                        let text = self.materialize_scrivener_assets(item)?;
                        let unicode = story_core::unicode_hygiene::apply_input_policy(
                            &text,
                            Some(&project_language),
                            effective_unicode_policy,
                        )
                        .map_err(AppError::Domain)?;
                        unicode_findings = unicode_findings.saturating_add(unicode.findings.len());
                        unicode_normalised =
                            unicode_normalised.saturating_add(unicode.normalised_count);
                        let (_, expected) = self.load_scene_text(scene)?;
                        self.save_scene_text(scene, Some(&expected), &unicode.text)?;
                    }
                    if let Some(notes) = item.notes_markdown.as_deref()
                        && !notes.is_empty()
                    {
                        let bytes = notes.as_bytes().to_vec();
                        let reference = story_reading::ReferenceDocument {
                            title: format!("{} — Scrivener notes", title),
                            media_type: "text/markdown".into(),
                            sha256: format!("{:x}", Sha256::digest(&bytes)),
                            source_bytes: bytes,
                            extracted_text: notes.to_owned(),
                            language_code: None,
                            original_source: None,
                        };
                        let reading = self.import_reading_document(
                            &reference,
                            &format!(
                                "{}#{}:notes",
                                inventory.source_path, item.source_document_id
                            ),
                        )?;
                        destinations.push(("reading", reading.to_string(), "notes"));
                    }
                    imported_scenes.push(scene);
                    publication_entities
                        .entry(item.source_document_id.clone())
                        .or_default()
                        .push((Some(scene), None));
                    destinations.push(("scene", scene.to_string(), "scene"));
                }
                Target::FrontMatter | Target::BackMatter => {
                    if item.content_markdown.is_some() {
                        let kind = if decision.destination_kind == Target::FrontMatter {
                            ContentUnitKind::FrontMatter
                        } else {
                            ContentUnitKind::BackMatter
                        };
                        let position = if kind == ContentUnitKind::FrontMatter {
                            &mut front_matter_position
                        } else {
                            &mut back_matter_position
                        };
                        let unit = self.create_content_unit(kind, title, None, *position, None)?;
                        *position = position.checked_add(1).ok_or_else(|| {
                            AppError::Domain("matter ordering position overflow".into())
                        })?;
                        let text = self.materialize_scrivener_assets(item)?;
                        let unicode = story_core::unicode_hygiene::apply_input_policy(
                            &text,
                            Some(&project_language),
                            effective_unicode_policy,
                        )
                        .map_err(AppError::Domain)?;
                        unicode_findings = unicode_findings.saturating_add(unicode.findings.len());
                        unicode_normalised =
                            unicode_normalised.saturating_add(unicode.normalised_count);
                        let (_, expected) = self.load_content_unit_text(unit)?;
                        self.save_content_unit_text(unit, Some(&expected), &unicode.text)?;
                        // Alternative matter belongs to named publication
                        // editions. Keep it in the project but exclude it
                        // from ordinary compilation until selected explicitly.
                        self.set_content_unit_included(unit, false)?;
                        publication_entities
                            .entry(item.source_document_id.clone())
                            .or_default()
                            .push((None, Some(unit)));
                        destinations.push(("content_unit", unit.to_string(), kind.as_str()));
                    }
                }
                Target::Research => {
                    let source_text = item
                        .content_markdown
                        .as_deref()
                        .or(item.notes_markdown.as_deref())
                        .or(item.synopsis.as_deref())
                        .unwrap_or_default();
                    let bytes = source_text.as_bytes().to_vec();
                    let reference = story_reading::ReferenceDocument {
                        title: title.to_owned(),
                        media_type: "text/markdown".into(),
                        sha256: format!("{:x}", Sha256::digest(&bytes)),
                        source_bytes: bytes,
                        extracted_text: source_text.to_owned(),
                        language_code: None,
                        original_source: None,
                    };
                    let id = self.import_reading_document(
                        &reference,
                        &format!("{}#{}", inventory.source_path, item.source_document_id),
                    )?;
                    destinations.push(("reading", id.to_string(), "research"));
                }
            }

            let source_item = SourceItemId::new();
            let raw_fields = serde_json::to_string(&serde_json::json!({
                "binder_item": item,
                "mapping_decision": decision
            }))
            .map_err(|error| AppError::Domain(error.to_string()))?;
            let fingerprint = format!("{:x}", Sha256::digest(raw_fields.as_bytes()));
            self.store
                .record_source_item(story_storage::ImportSourceItemRecord {
                    id: source_item,
                    run,
                    source_document_id: &item.source_document_id,
                    source_sheet: None,
                    source_row: Some(item.position.saturating_add(1)),
                    fingerprint: &fingerprint,
                    inventory_type: item.type_code.as_deref().unwrap_or("binder-item"),
                    raw_fields: &raw_fields,
                })?;
            for (destination_type, destination_id, mapped_type) in destinations {
                self.store
                    .record_provenance(story_storage::EntityProvenanceRecord {
                        id: ProvenanceId::new(),
                        source_item,
                        destination_type,
                        destination_id: &destination_id,
                        source_field: None,
                        destination_field: Some(mapped_type),
                        mapping: "scrivener-preview-v1",
                    })?;
            }
            unsupported.extend(item.unsupported.iter().cloned());
        }

        self.create_scrivener_edition_profiles(inventory, plan, run, &publication_entities)?;

        // Keep imports deterministic and preserve binder order separately from
        // fictional chronology.
        unsupported.sort();
        unsupported.dedup();
        let status = if unsupported.is_empty() && inventory.warnings.is_empty() {
            "completed"
        } else {
            "incomplete"
        };
        self.store.finish_import_run(
            run,
            status,
            &{
                let mut warnings = inventory.warnings.clone();
                if let Some(feedback) = import_unicode_feedback(
                    effective_unicode_policy,
                    unicode_findings,
                    unicode_normalised,
                ) {
                    warnings.push(feedback);
                }
                format!(
                "{} binder items; {} manuscript entries; {} research references; {} skipped; warnings: {}",
                inventory.items.len(),
                preview.manuscript_items,
                preview.research_items,
                preview.skipped_items,
                    warnings.join("; ")
                )
            },
            &unsupported.join("; "),
        )?;
        Ok((run, imported_scenes))
    }

    fn create_scrivener_edition_profiles(
        &mut self,
        inventory: &story_import::ScrivenerProjectInventory,
        plan: &story_import::ScrivenerImportPlan,
        run: ImportRunId,
        publication_entities: &ScrivenerPublicationEntities,
    ) -> Result<()> {
        use story_import::ScrivenerDestinationKind as Destination;

        let Some(settings) = inventory.compile_settings.as_ref() else {
            return Ok(());
        };
        let decisions = plan
            .decisions
            .iter()
            .map(|decision| (decision.source_document_id.as_str(), decision))
            .collect::<std::collections::BTreeMap<_, _>>();
        let root = self.project_root().to_path_buf();
        let profile_dir = root.join(".writers-ide/scrivener-profiles");

        for (format_index, format) in settings.formats.iter().enumerate() {
            let proposed =
                scrivener_compile_presentation(inventory, plan, &format.source_format_id)?;
            let assembly =
                self.create_assembly(&format!("Scrivener · {}", format.source_format_id))?;
            let mut assembly_position = 0u32;
            let mut profile_warnings = proposed.warnings;
            let mut presentation = proposed.presentation;

            for item in &inventory.items {
                let Some(decision) = decisions.get(item.source_document_id.as_str()) else {
                    continue;
                };
                let Some(entities) = publication_entities.get(&item.source_document_id) else {
                    continue;
                };
                let publication_kind = matches!(
                    decision.destination_kind,
                    Destination::Section
                        | Destination::Chapter
                        | Destination::Scene
                        | Destination::FrontMatter
                        | Destination::BackMatter
                );
                let source_included = item.include_in_compile != Some(false);
                let mut included =
                    decision.include_in_import && publication_kind && source_included;
                let mut suppress_body = false;

                match decision.destination_kind {
                    Destination::FrontMatter => {
                        included = decision.include_in_import
                            && format.add_default_front_matter == Some(true)
                            && format.default_front_matter_id.as_deref()
                                == Some(item.source_document_id.as_str());
                    }
                    Destination::BackMatter => {
                        included = decision.include_in_import
                            && format.add_default_back_matter == Some(true)
                            && format.default_back_matter_id.as_deref()
                                == Some(item.source_document_id.as_str());
                    }
                    _ => {}
                }

                if included
                    && publication_kind
                    && let Some(section_type) = inventory.effective_section_type_id(item)
                {
                    let section_type_name = inventory
                        .section_types
                        .get(section_type)
                        .map(String::as_str)
                        .unwrap_or("unlabelled");
                    if let Some(layout_id) = format.section_layouts.get(section_type) {
                        if let Some(layout) = format.layouts.get(layout_id) {
                            suppress_body = layout.include_text == Some(false);
                        } else {
                            profile_warnings.push(format!(
                                "Scrivener layout '{layout_id}' for '{}' (section type '{section_type_name}') is unavailable in format '{}'",
                                item.title, format.source_format_id,
                            ));
                        }
                    } else {
                        profile_warnings.push(format!(
                            "'{}' (Scrivener section type '{section_type_name}') has no layout assignment in format '{}'",
                            item.title, format.source_format_id,
                        ));
                    }
                }

                for (scene, content) in entities {
                    if let Some(scene) = scene {
                        let assembly_item =
                            self.add_assembly_scene(assembly, *scene, assembly_position)?;
                        if !included {
                            self.set_assembly_item_included(assembly_item, false)?;
                        } else if suppress_body {
                            presentation
                                .suppress_body_unit_ids
                                .insert(assembly_item.to_string());
                        }
                        assembly_position = assembly_position.checked_add(1).ok_or_else(|| {
                            AppError::Domain("Scrivener edition ordering overflow".into())
                        })?;
                    }
                    if let Some(content) = content {
                        let assembly_item =
                            self.add_assembly_content_unit(assembly, *content, assembly_position)?;
                        if !included {
                            self.set_assembly_item_included(assembly_item, false)?;
                        } else if suppress_body {
                            presentation
                                .suppress_body_unit_ids
                                .insert(assembly_item.to_string());
                        }
                        assembly_position = assembly_position.checked_add(1).ok_or_else(|| {
                            AppError::Domain("Scrivener edition ordering overflow".into())
                        })?;
                    }
                }
            }

            profile_warnings.sort();
            profile_warnings.dedup();
            let profile = ScrivenerEditionProfile {
                version: 1,
                source_format_id: format.source_format_id.clone(),
                display_name: scrivener_format_display_name(&format.source_format_id, format_index),
                assembly_id: assembly.to_string(),
                presentation,
                warnings: profile_warnings,
            };
            let filename = format!("{run}-{format_index}.json");
            let destination = profile_dir.join(filename);
            let serialized = serde_json::to_vec_pretty(&profile)
                .map_err(|error| AppError::Domain(error.to_string()))?;
            write_project_file_atomically(&destination, &serialized)?;
        }
        Ok(())
    }

    /// Return imported Scrivener profiles in stable source order.
    pub fn list_scrivener_edition_profiles(&self) -> Result<Vec<ScrivenerEditionProfile>> {
        let directory = self.project_root().join(".writers-ide/scrivener-profiles");
        let entries = match fs::read_dir(&directory) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(AppError::Io(error)),
        };
        let mut paths = entries
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|path| {
                path.extension()
                    .is_some_and(|extension| extension == "json")
            })
            .collect::<Vec<_>>();
        paths.sort();
        paths
            .into_iter()
            .enumerate()
            .map(|(index, path)| {
                let bytes = fs::read(&path)?;
                let mut profile: ScrivenerEditionProfile =
                    serde_json::from_slice(&bytes).map_err(|error| {
                        AppError::Domain(format!("invalid Scrivener edition profile: {error}"))
                    })?;
                if profile.version != 1
                    || profile.source_format_id.trim().is_empty()
                    || uuid::Uuid::parse_str(&profile.assembly_id).is_err()
                {
                    return Err(AppError::Domain(
                        "invalid Scrivener edition profile identity".into(),
                    ));
                }
                if profile.display_name.trim().is_empty() {
                    profile.display_name =
                        scrivener_format_display_name(&profile.source_format_id, index);
                }
                profile.presentation.validate().map_err(AppError::Domain)?;
                Ok(profile)
            })
            .collect()
    }

    /// Compile a saved Scrivener profile using an explicitly selected WIDE
    /// output format and project-relative destination.
    pub fn compile_scrivener_edition_profile(
        &self,
        profile: &ScrivenerEditionProfile,
        format: story_document::CompileFormat,
        output: &str,
        overwrite: bool,
    ) -> Result<Vec<PathBuf>> {
        let artifact = self.compile_scrivener_edition_profile_artifact(profile, format)?;
        // `publish_compile_artifact` interprets relative destinations against
        // the canonical project root. Pre-joining the possibly relative root
        // here would cause that path to be joined a second time.
        self.publish_compile_artifact(output, &artifact, overwrite)
    }

    /// Render a saved Scrivener layout for an author-selected destination in
    /// the terminal Save As browser. Publication remains a separate operation
    /// so the browser can safely write outside the project directory.
    pub fn compile_scrivener_edition_profile_artifact(
        &self,
        profile: &ScrivenerEditionProfile,
        format: story_document::CompileFormat,
    ) -> Result<story_document::CompileArtifact> {
        let output = format!("exports/scrivener-edition.{}", format.extension());
        let recipe = scrivener_profile_recipe(profile, format, &output)?;
        let mut artifact = self.compile_edition_artifact_recording_failure(&recipe)?;
        artifact
            .diagnostics
            .extend(scrivener_profile_warning_diagnostics(profile));
        Ok(artifact)
    }

    fn materialize_scrivener_assets(
        &self,
        item: &story_import::ScrivenerBinderItem,
    ) -> Result<String> {
        let mut markdown = item.content_markdown.clone().unwrap_or_default();
        for asset in &item.embedded_assets {
            let digest = format!("{:x}", Sha256::digest(&asset.bytes));
            if digest != asset.sha256 {
                return Err(AppError::Domain(format!(
                    "Scrivener image digest mismatch for source document {}",
                    item.source_document_id
                )));
            }
            let extension = match (asset.media_type.as_str(), asset.extension.as_str()) {
                ("image/png", "png") => "png",
                ("image/jpeg", "jpg") => "jpg",
                _ => {
                    return Err(AppError::Domain(format!(
                        "unsupported Scrivener image type {}",
                        asset.media_type
                    )));
                }
            };
            let relative = format!("attachments/scrivener-{}.{}", digest, extension);
            reject_project_symlink_components(self.project_root(), &relative)?;
            let path = self.project_root().join(&relative);
            fs::create_dir_all(path.parent().expect("attachment path has a parent"))?;
            match fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
            {
                Ok(mut file) => {
                    use std::io::Write;
                    if let Err(error) = file.write_all(&asset.bytes).and_then(|()| file.sync_all())
                    {
                        let _ = fs::remove_file(&path);
                        return Err(AppError::Io(error));
                    }
                }
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                    let existing = fs::read(&path)?;
                    if format!("{:x}", Sha256::digest(&existing)) != digest {
                        return Err(AppError::Domain(format!(
                            "existing project attachment does not match imported image {digest}"
                        )));
                    }
                }
                Err(error) => return Err(AppError::Io(error)),
            }
            let image_markdown = format!("![Illustration]({relative})");
            if markdown.contains(&asset.placeholder) {
                markdown = markdown.replace(&asset.placeholder, &image_markdown);
            } else if !markdown.contains(&image_markdown) {
                return Err(AppError::Domain(format!(
                    "Scrivener image placeholder is missing from source document {}",
                    item.source_document_id
                )));
            }
        }
        Ok(markdown)
    }

    pub fn get_import_run_summary(
        &self,
        run: ImportRunId,
    ) -> Result<story_storage::ImportRunSummary> {
        Ok(self.store.get_import_run_summary(run)?)
    }
    pub fn merge_review_text(
        &mut self,
        scene: SceneId,
        base: &str,
        reviewed_text: &str,
    ) -> Result<story_import::ThreeWayMerge> {
        let (current, expected_hash) = self.load_scene_text(scene)?;
        let result = story_import::three_way_merge(base, &current, reviewed_text);
        if let Some(merged) = &result.merged_text {
            self.save_scene_text(scene, Some(&expected_hash), merged)?;
        }
        Ok(result)
    }
    pub fn resolve_review_text(
        &mut self,
        scene: SceneId,
        base: &str,
        reviewed_text: &str,
        choices: &[story_import::MergeConflictChoice],
    ) -> Result<String> {
        let (current, expected_hash) = self.load_scene_text(scene)?;
        let merged = story_import::resolve_three_way_merge(base, &current, reviewed_text, choices)
            .map_err(AppError::Domain)?;
        self.save_scene_text(scene, Some(&expected_hash), &merged)?;
        Ok(merged)
    }
    pub fn merge_docx_review(
        &mut self,
        scene: SceneId,
        base: &str,
        review_file: impl AsRef<Path>,
        accept_changes: bool,
    ) -> Result<story_import::ThreeWayMerge> {
        let reviewed = story_import::docx_review_text(review_file, accept_changes)
            .map_err(|error| AppError::Domain(error.to_string()))?;
        self.merge_review_text(scene, base, &reviewed)
    }
    pub fn inspect_docx_review(
        &self,
        review_file: impl AsRef<Path>,
    ) -> Result<Vec<story_import::DocxReviewItem>> {
        story_import::inspect_docx_review(review_file)
            .map_err(|error| AppError::Domain(error.to_string()))
    }
    pub fn get_reading_document(
        &self,
        id: ReadingId,
    ) -> Result<story_storage::ReadingDocumentRecord> {
        Ok(self.store.get_reading_document(id)?)
    }
    pub fn list_reading_documents(&self) -> Result<Vec<story_storage::ReadingDocumentRecord>> {
        Ok(self.store.list_reading_documents()?)
    }
    pub fn list_removed_reading_documents(
        &self,
    ) -> Result<Vec<story_storage::ReadingDocumentRecord>> {
        Ok(self.store.list_archived_reading_documents()?)
    }
    pub fn remove_reading_document(&mut self, id: ReadingId) -> Result<()> {
        Ok(self.store.archive_reading_document(id)?)
    }
    pub fn restore_reading_document(&mut self, id: ReadingId) -> Result<()> {
        Ok(self.store.restore_reading_document(id)?)
    }
    pub fn reload_reading_document(
        &mut self,
        id: ReadingId,
        document: &story_reading::ReferenceDocument,
    ) -> Result<()> {
        Ok(self.store.reload_reading_document(id, document)?)
    }
    pub fn search_reading(&self, terms: &str) -> Result<Vec<(ReadingId, String, String)>> {
        Ok(self.store.search_reading(terms)?)
    }
    pub fn create_reading_annotation(
        &mut self,
        id: ReadingId,
        draft: &ReadingAnnotationDraft,
    ) -> Result<AnnotationId> {
        Ok(self.store.create_reading_annotation(id, draft)?)
    }
    pub fn list_reading_annotations(
        &self,
        id: ReadingId,
    ) -> Result<Vec<story_storage::ReadingAnnotationRecord>> {
        Ok(self.store.list_reading_annotations(id)?)
    }
    pub fn create_reading_bookmark(
        &mut self,
        id: ReadingId,
        title: &str,
        offset: u64,
    ) -> Result<BookmarkId> {
        Ok(self.store.create_reading_bookmark(id, title, offset)?)
    }
    pub fn list_reading_bookmarks(
        &self,
        id: ReadingId,
    ) -> Result<Vec<story_storage::ReadingBookmarkRecord>> {
        Ok(self.store.list_reading_bookmarks(id)?)
    }
    pub fn set_reading_checkpoint(&mut self, id: ReadingId, progress: u64) -> Result<()> {
        Ok(self.store.set_reading_checkpoint(id, progress)?)
    }
    pub fn reading_checkpoint(&self, id: ReadingId) -> Result<Option<u64>> {
        Ok(self.store.reading_checkpoint(id)?)
    }
    pub fn create_reading_term(
        &mut self,
        id: ReadingId,
        kind: &str,
        name: &str,
        aliases: &str,
        description: &str,
    ) -> Result<ReadingTermId> {
        Ok(self
            .store
            .create_reading_term(id, kind, name, aliases, description)?)
    }
    pub fn list_reading_terms(
        &self,
        id: ReadingId,
    ) -> Result<Vec<story_storage::ReadingTermRecord>> {
        Ok(self.store.list_reading_terms(id)?)
    }
    pub fn link_reading_entity(
        &mut self,
        doc: ReadingId,
        annotation: Option<AnnotationId>,
        target: EntityRef,
        relation: &str,
    ) -> Result<()> {
        Ok(self
            .store
            .link_reading_entity(doc, annotation, target, relation)?)
    }
    pub fn reading_entity_links(
        &self,
        document: ReadingId,
    ) -> Result<Vec<story_storage::ReadingEntityLinkRecord>> {
        Ok(self.store.reading_entity_links(document)?)
    }
    pub fn backlinks(&self, target: EntityRef) -> Result<Vec<StoryLink>> {
        Ok(self.store.backlinks(target)?)
    }
    pub fn outgoing_links(&self, source: EntityRef) -> Result<Vec<StoryLink>> {
        Ok(self.store.outgoing_links(source)?)
    }
    pub fn expand_scene_transclusions(
        &self,
        scene: SceneId,
    ) -> Result<Vec<story_storage::TranscludedPassage>> {
        self.expand_document_inclusions(EntityRef::Scene(scene))
    }
    pub fn expand_document_inclusions(
        &self,
        root: EntityRef,
    ) -> Result<Vec<story_storage::TranscludedPassage>> {
        Ok(self.store.expand_document_inclusions(root)?)
    }
    pub fn broken_links(&self) -> Result<Vec<story_storage::BrokenLink>> {
        Ok(self.store.broken_links()?)
    }
    pub fn save_scene_query(&mut self, query: &SavedSceneQuery) -> Result<()> {
        Ok(self.store.save_scene_query(query)?)
    }
    pub fn set_scene_query_expression(
        &mut self,
        query: QueryId,
        expression: Option<&QueryExpression>,
    ) -> Result<()> {
        Ok(self.store.set_scene_query_expression(query, expression)?)
    }
    pub fn get_scene_query_expression(&self, query: QueryId) -> Result<Option<QueryExpression>> {
        Ok(self.store.get_scene_query_expression(query)?)
    }
    pub fn list_saved_queries(&self) -> Result<Vec<story_storage::SavedQuerySummary>> {
        Ok(self.store.list_saved_queries()?)
    }
    /// Save a named report definition in the project so it travels with the
    /// project directory and can be edited or rerun on another computer.
    pub fn save_analysis_report_definition(
        &self,
        definition: &story_analysis::report_builder::ReportDefinition,
    ) -> Result<PathBuf> {
        let contents = definition
            .to_toml()
            .map_err(|error| AppError::Domain(format!("invalid report definition: {error}")))?;
        let path = analysis_report_path(self.project_root(), &definition.name)?;
        write_project_file_atomically(&path, contents.as_bytes())?;
        Ok(path)
    }
    pub fn load_analysis_report_definition(
        &self,
        name: &str,
    ) -> Result<Option<story_analysis::report_builder::ReportDefinition>> {
        let path = analysis_report_path(self.project_root(), name)?;
        match fs::symlink_metadata(&path) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => {
                return Err(AppError::Domain(format!(
                    "inspect saved report {}: {error}",
                    path.display()
                )));
            }
            Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_file() => {
                return Err(AppError::Domain(
                    "saved report must be a regular project file".into(),
                ));
            }
            Ok(_) => {}
        }
        let contents = fs::read_to_string(&path)
            .map_err(|error| AppError::Domain(format!("read saved report: {error}")))?;
        story_analysis::report_builder::ReportDefinition::from_toml(&contents)
            .map(Some)
            .map_err(|error| AppError::Domain(format!("parse saved report: {error}")))
    }
    pub fn list_analysis_report_definitions(
        &self,
    ) -> Result<Vec<story_analysis::report_builder::ReportDefinition>> {
        let directory = analysis_report_directory(self.project_root())?;
        let entries = match fs::read_dir(&directory) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => {
                return Err(AppError::Domain(format!(
                    "list saved reports {}: {error}",
                    directory.display()
                )));
            }
        };
        let mut reports = Vec::new();
        for entry in entries {
            let entry = entry
                .map_err(|error| AppError::Domain(format!("read saved report entry: {error}")))?;
            let path = entry.path();
            if path.extension().is_none_or(|extension| extension != "toml") {
                continue;
            }
            if entry
                .file_type()
                .map_err(|error| AppError::Domain(format!("inspect saved report: {error}")))?
                .is_symlink()
            {
                return Err(AppError::Domain(
                    "saved report directory contains a symbolic link".into(),
                ));
            }
            let contents = fs::read_to_string(&path)
                .map_err(|error| AppError::Domain(format!("read saved report: {error}")))?;
            reports.push(
                story_analysis::report_builder::ReportDefinition::from_toml(&contents)
                    .map_err(|error| AppError::Domain(format!("parse saved report: {error}")))?,
            );
        }
        reports.sort_by_key(|report| report.name.to_lowercase());
        Ok(reports)
    }
    /// Rename or replace a saved report definition without exposing its path
    /// to the terminal UI. When the name changes, publish the new definition
    /// first and remove the old file only after the replacement is durable.
    /// If cleanup fails, both definitions remain available and the error is
    /// reported rather than losing the saved report.
    pub fn update_analysis_report_definition(
        &self,
        previous_name: &str,
        definition: &story_analysis::report_builder::ReportDefinition,
    ) -> Result<PathBuf> {
        let contents = definition
            .to_toml()
            .map_err(|error| AppError::Domain(format!("invalid report definition: {error}")))?;
        let previous_path = analysis_report_path(self.project_root(), previous_name)?;
        let target_path = analysis_report_path(self.project_root(), &definition.name)?;
        validate_saved_report_file(&previous_path)?;
        if previous_path != target_path {
            match fs::symlink_metadata(&target_path) {
                Ok(_) => {
                    return Err(AppError::Domain(format!(
                        "a saved report named '{}' already exists",
                        definition.name
                    )));
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    return Err(AppError::Domain(format!(
                        "inspect destination report {}: {error}",
                        target_path.display()
                    )));
                }
            }
        }
        write_project_file_atomically(&target_path, contents.as_bytes())?;
        if previous_path != target_path {
            fs::remove_file(&previous_path).map_err(|error| {
                AppError::Domain(format!(
                    "saved report was renamed to {}, but the previous file could not be removed: {error}",
                    target_path.display()
                ))
            })?;
            sync_output_directory(previous_path.parent().expect("report path has a parent"))?;
        }
        Ok(target_path)
    }
    /// Remove one saved report definition after rejecting links and non-file
    /// paths. Callers must obtain author confirmation before invoking this.
    pub fn delete_analysis_report_definition(&self, name: &str) -> Result<()> {
        let path = analysis_report_path(self.project_root(), name)?;
        validate_saved_report_file(&path)?;
        fs::remove_file(&path)
            .map_err(|error| AppError::Domain(format!("delete saved report: {error}")))?;
        sync_output_directory(path.parent().expect("report path has a parent"))?;
        Ok(())
    }
    pub fn run_scene_query(&self, query: QueryId) -> Result<Vec<SceneId>> {
        Ok(self.store.run_scene_query(query)?)
    }
    pub fn explain_scene_query_match(
        &self,
        query: QueryId,
        scene: SceneId,
    ) -> Result<Vec<story_core::QueryEvidence>> {
        Ok(self.store.explain_scene_query_match(query, scene)?)
    }
    pub fn record_character_absence(
        &mut self,
        scene: SceneId,
        character: CharacterId,
        notes: &str,
    ) -> Result<()> {
        Ok(self
            .store
            .record_character_absence(scene, character, notes)?)
    }
    pub fn clear_character_absence(
        &mut self,
        scene: SceneId,
        character: CharacterId,
    ) -> Result<()> {
        Ok(self.store.clear_character_absence(scene, character)?)
    }
    pub fn set_query_assertions(
        &mut self,
        query: QueryId,
        assertions: &[QueryAssertion],
    ) -> Result<()> {
        Ok(self.store.set_query_assertions(query, assertions)?)
    }
    pub fn get_query_assertions(&self, query: QueryId) -> Result<Vec<QueryAssertion>> {
        Ok(self.store.get_query_assertions(query)?)
    }
    pub fn search_scenes(&self, terms: &str) -> Result<Vec<SceneId>> {
        Ok(self.store.search_scenes(terms)?)
    }
    pub fn search_project(
        &self,
        terms: &str,
        limit: u32,
    ) -> Result<Vec<story_storage::ProjectSearchHit>> {
        Ok(self.store.search_project(terms, limit)?)
    }
    pub fn rebuild_project_search_index(&mut self) -> Result<()> {
        Ok(self.store.rebuild_project_search_index()?)
    }
    pub fn define_custom_field(&mut self, def: &CustomFieldDefinition) -> Result<()> {
        Ok(self.store.define_custom_field(def)?)
    }
    pub fn define_custom_field_for_owners(
        &mut self,
        def: &CustomFieldDefinition,
        owners: &[CustomFieldOwnerKind],
    ) -> Result<()> {
        Ok(self.store.define_custom_field_for_owners(def, owners)?)
    }

    /// Ensure the Book owner has the standard front-matter fields requested
    /// for publication. These are ordinary typed custom fields in the existing
    /// metadata store, so project-level values, Outliner columns and compiler
    /// substitutions all share the same identity and persistence path.
    ///
    /// This is deliberately opt-in: callers should invoke it when an author
    /// opens Book Metadata, not as a side effect of opening an arbitrary
    /// project. Existing same-name fields are reused only when already
    /// applicable to Book; a conflicting field is reported without creating
    /// a partial set of standard fields.
    pub fn ensure_standard_book_publication_fields(&mut self) -> Result<Vec<String>> {
        let fields = [
            ("sub-title", FieldType::Text),
            ("publication-date", FieldType::Text),
            ("publication-year", FieldType::Integer),
            ("publisher-imprint", FieldType::Text),
            ("publisher-details", FieldType::LongText),
            ("isbn", FieldType::Text),
            ("edition", FieldType::Text),
            ("copyright-holder", FieldType::Text),
            ("rights-statement", FieldType::LongText),
            ("disclaimer", FieldType::LongText),
        ];
        let all = self.list_custom_field_definitions()?;
        let archived = self.list_archived_custom_field_definitions()?;
        let book = self.custom_field_definitions_for_owner(CustomFieldOwnerKind::Book)?;
        let book_ids = book
            .iter()
            .map(|definition| definition.id)
            .collect::<std::collections::BTreeSet<_>>();

        let conflicts = fields
            .iter()
            .filter_map(|(name, _)| {
                all.iter()
                    .chain(archived.iter())
                    .find(|definition| {
                        definition.name == *name && !book_ids.contains(&definition.id)
                    })
                    .map(|definition| definition.name.clone())
            })
            .collect::<Vec<_>>();
        if !conflicts.is_empty() {
            return Err(AppError::Domain(format!(
                "standard Book metadata field names conflict with existing or archived custom fields; rename or restore them before continuing: {}",
                conflicts.join(", ")
            )));
        }

        let mut created = Vec::new();
        for (name, field_type) in fields {
            if book.iter().any(|definition| definition.name == name) {
                continue;
            }
            self.define_custom_field_for_owners(
                &CustomFieldDefinition {
                    id: FieldId::new(),
                    name: name.to_owned(),
                    field_type,
                    required: false,
                    default_value: None,
                    enum_values: Vec::new(),
                    reference_kind: None,
                },
                &[CustomFieldOwnerKind::Book],
            )?;
            created.push(name.to_owned());
        }
        Ok(created)
    }

    /// Ensure the optional Character Gender field exists using the shared
    /// typed metadata model. The author-facing standard choices are Male,
    /// Female and Other; clearing the optional field represents blank. Keep
    /// legacy choices in the schema so upgrading an existing project never
    /// invalidates its stored values, while the Character inspector exposes
    /// only the standard choices.
    pub fn ensure_standard_character_gender_field(&mut self) -> Result<bool> {
        let characters =
            self.custom_field_definitions_for_owner(CustomFieldOwnerKind::Character)?;
        if let Some(definition) = characters
            .iter()
            .find(|definition| definition.name.eq_ignore_ascii_case("Gender"))
        {
            if definition.field_type != FieldType::Enum {
                return Err(AppError::Domain(
                    "the standard Character Gender field must be a choice field".into(),
                ));
            }
            let mut choices = definition.enum_values.clone();
            let mut changed = false;
            for choice in ["Male", "Female", "Other"] {
                if !choices
                    .iter()
                    .any(|existing| existing.eq_ignore_ascii_case(choice))
                {
                    choices.push(choice.into());
                }
            }
            if choices != definition.enum_values {
                self.update_custom_field_enum_values(definition.id, &choices)?;
                changed = true;
            }
            if definition.required {
                self.update_custom_field_required(definition.id, false)?;
                changed = true;
            }
            if matches!(
                definition.default_value.as_ref(),
                Some(FieldValue::Enum(value)) if value.eq_ignore_ascii_case("Unspecified")
            ) {
                self.update_custom_field_default(definition.id, None)?;
                changed = true;
            }
            return Ok(changed);
        }
        if self
            .list_custom_field_definitions()?
            .into_iter()
            .chain(self.list_archived_custom_field_definitions()?)
            .any(|definition| definition.name.eq_ignore_ascii_case("Gender"))
        {
            return Err(AppError::Domain(
                "a non-Character or archived field already uses the name Gender; rename or restore it before adding the standard Character field".into(),
            ));
        }
        self.define_custom_field_for_owners(
            &CustomFieldDefinition {
                id: FieldId::new(),
                name: "Gender".into(),
                field_type: FieldType::Enum,
                required: false,
                default_value: None,
                enum_values: vec!["Male".into(), "Female".into(), "Other".into()],
                reference_kind: None,
            },
            &[CustomFieldOwnerKind::Character],
        )?;
        Ok(true)
    }

    /// Add the author-approved baseline dossier details through the existing
    /// typed Character metadata system. Existing fields and values are never
    /// replaced; the operation is safe to call whenever Characters opens.
    pub fn ensure_standard_character_dossier_fields(&mut self) -> Result<Vec<String>> {
        let definitions = [
            ("Age / age range", FieldType::Text),
            ("Pronunciation", FieldType::Text),
            ("Initials", FieldType::Text),
            ("Pronouns", FieldType::Text),
            ("Occupation / function", FieldType::LongText),
            ("Personality", FieldType::LongText),
            ("Birthplace / origin", FieldType::LongText),
            ("Family situation", FieldType::LongText),
            ("Education", FieldType::LongText),
            ("Formative experience", FieldType::LongText),
        ];
        let character_fields =
            self.custom_field_definitions_for_owner(CustomFieldOwnerKind::Character)?;
        let all_fields = self
            .list_custom_field_definitions()?
            .into_iter()
            .chain(self.list_archived_custom_field_definitions()?)
            .collect::<Vec<_>>();
        for (name, field_type) in definitions {
            if let Some(existing) = character_fields
                .iter()
                .find(|definition| definition.name.eq_ignore_ascii_case(name))
            {
                if existing.field_type != field_type {
                    return Err(AppError::Domain(format!(
                        "the standard Character field '{name}' has an incompatible type"
                    )));
                }
                continue;
            }
            if all_fields
                .iter()
                .any(|definition| definition.name.eq_ignore_ascii_case(name))
            {
                return Err(AppError::Domain(format!(
                    "another or archived field already uses the standard Character name '{name}'"
                )));
            }
        }
        let mut created = Vec::new();
        if self.ensure_standard_character_gender_field()? {
            created.push("Gender".to_owned());
        }
        for (name, field_type) in definitions {
            if character_fields
                .iter()
                .any(|definition| definition.name.eq_ignore_ascii_case(name))
            {
                continue;
            }
            self.define_custom_field_for_owners(
                &CustomFieldDefinition {
                    id: FieldId::new(),
                    name: name.into(),
                    field_type,
                    required: false,
                    default_value: None,
                    enum_values: Vec::new(),
                    reference_kind: None,
                },
                &[CustomFieldOwnerKind::Character],
            )?;
            created.push(name.into());
        }
        Ok(created)
    }
    pub fn rename_custom_field(&mut self, field: FieldId, name: &str) -> Result<()> {
        Ok(self.store.rename_custom_field(field, name)?)
    }
    pub fn update_custom_field_required(&mut self, field: FieldId, required: bool) -> Result<()> {
        Ok(self.store.update_custom_field_required(field, required)?)
    }
    pub fn update_custom_field_default(
        &mut self,
        field: FieldId,
        default: Option<&FieldValue>,
    ) -> Result<()> {
        Ok(self.store.update_custom_field_default(field, default)?)
    }
    pub fn update_custom_field_enum_values(
        &mut self,
        field: FieldId,
        values: &[String],
    ) -> Result<()> {
        Ok(self.store.update_custom_field_enum_values(field, values)?)
    }
    pub fn list_custom_field_definitions(&self) -> Result<Vec<CustomFieldDefinition>> {
        Ok(self.store.list_custom_field_definitions()?)
    }
    pub fn list_archived_custom_field_definitions(&self) -> Result<Vec<CustomFieldDefinition>> {
        Ok(self.store.list_archived_custom_field_definitions()?)
    }
    pub fn archive_custom_field(&mut self, field: FieldId) -> Result<()> {
        Ok(self.store.archive_custom_field(field)?)
    }
    pub fn restore_custom_field(&mut self, field: FieldId) -> Result<()> {
        Ok(self.store.restore_custom_field(field)?)
    }
    pub fn scene_custom_field_values(
        &self,
        scene: SceneId,
    ) -> Result<Vec<(CustomFieldDefinition, Option<FieldValue>)>> {
        Ok(self.store.scene_custom_field_values(scene)?)
    }
    pub fn custom_field_definitions_for_owner(
        &self,
        owner: CustomFieldOwnerKind,
    ) -> Result<Vec<CustomFieldDefinition>> {
        Ok(self.store.custom_field_definitions_for_owner(owner)?)
    }
    pub fn custom_field_values_for_owner(
        &self,
        owner: CustomFieldOwner,
    ) -> Result<Vec<(CustomFieldDefinition, Option<FieldValue>)>> {
        Ok(self.store.custom_field_values_for_owner(owner)?)
    }
    pub fn character_enum_values_for_field(
        &self,
        field: FieldId,
    ) -> Result<Vec<(CharacterId, String)>> {
        Ok(self.store.character_enum_values_for_field(field)?)
    }
    pub fn character_categorical_values_for_field(
        &self,
        field: FieldId,
    ) -> Result<Vec<(CharacterId, String)>> {
        Ok(self.store.character_categorical_values_for_field(field)?)
    }
    pub fn set_custom_field_for_owner(
        &mut self,
        owner: CustomFieldOwner,
        field: FieldId,
        value: &FieldValue,
    ) -> Result<()> {
        Ok(self.store.set_custom_field_for_owner(owner, field, value)?)
    }
    pub fn clear_custom_field_for_owner(
        &mut self,
        owner: CustomFieldOwner,
        field: FieldId,
    ) -> Result<()> {
        Ok(self.store.clear_custom_field_for_owner(owner, field)?)
    }
    /// Validate a selected-owner custom metadata proposal and return its
    /// canonical definition plus before/after values without writing.
    pub fn preview_plugin_custom_metadata(
        &self,
        owner: CustomFieldOwner,
        field: FieldId,
        value: Option<FieldValue>,
    ) -> Result<(
        CustomFieldDefinition,
        Option<FieldValue>,
        Option<FieldValue>,
    )> {
        let values = self.custom_field_values_for_owner(owner)?;
        let (definition, before) = values
            .into_iter()
            .find(|(definition, _)| definition.id == field)
            .ok_or_else(|| {
                AppError::Domain(
                    "custom field is missing or does not apply to the selected item".into(),
                )
            })?;
        match &value {
            Some(value) => definition
                .validate(value)
                .map_err(|error| AppError::Domain(error.to_string()))?,
            None if definition.required => {
                return Err(AppError::Domain(
                    "a required custom metadata field cannot be cleared".into(),
                ));
            }
            None => {}
        }
        Ok((definition, before, value))
    }
    /// Apply one reviewed typed metadata value using the existing storage
    /// service. The inverse is conflict-checked against this exact field.
    pub fn set_custom_metadata_from_plugin(
        &mut self,
        owner: CustomFieldOwner,
        field: FieldId,
        value: Option<FieldValue>,
    ) -> Result<()> {
        let (_, before, after) = self.preview_plugin_custom_metadata(owner, field, value)?;
        match &after {
            Some(value) => self.set_custom_field_for_owner(owner, field, value)?,
            None => self.clear_custom_field_for_owner(owner, field)?,
        }
        self.last_plugin_character_creation = None;
        self.last_plugin_character_association = None;
        self.last_plugin_character_relationship = None;
        self.last_plugin_character_update = None;
        self.last_plugin_custom_metadata = Some(PluginCustomMetadataUndo {
            owner,
            field,
            before,
            after,
            applied: true,
        });
        Ok(())
    }
    pub fn can_undo_plugin_custom_metadata(&self) -> bool {
        self.last_plugin_custom_metadata
            .as_ref()
            .is_some_and(|undo| undo.applied)
    }
    pub fn can_redo_plugin_custom_metadata(&self) -> bool {
        self.last_plugin_custom_metadata
            .as_ref()
            .is_some_and(|undo| !undo.applied)
    }
    pub fn undo_plugin_custom_metadata(&mut self) -> Result<bool> {
        let Some(undo) = self.last_plugin_custom_metadata.clone() else {
            return Ok(false);
        };
        if !undo.applied {
            return Ok(false);
        }
        let current = self
            .custom_field_values_for_owner(undo.owner)?
            .into_iter()
            .find(|(definition, _)| definition.id == undo.field)
            .map(|(_, value)| value)
            .ok_or_else(|| {
                StorageError::Conflict(
                    "custom metadata definition or owner changed after plugin update".into(),
                )
            })?;
        if current != undo.after {
            return Err(StorageError::Conflict(
                "custom metadata changed after plugin update; Undo was refused to preserve that edit".into(),
            )
            .into());
        }
        match &undo.before {
            Some(value) => self.set_custom_field_for_owner(undo.owner, undo.field, value)?,
            None => self.clear_custom_field_for_owner(undo.owner, undo.field)?,
        }
        if let Some(current) = self.last_plugin_custom_metadata.as_mut() {
            current.applied = false;
        }
        Ok(true)
    }
    pub fn redo_plugin_custom_metadata(&mut self) -> Result<bool> {
        let Some(undo) = self.last_plugin_custom_metadata.clone() else {
            return Ok(false);
        };
        if undo.applied {
            return Ok(false);
        }
        let current = self
            .custom_field_values_for_owner(undo.owner)?
            .into_iter()
            .find(|(definition, _)| definition.id == undo.field)
            .map(|(_, value)| value)
            .ok_or_else(|| {
                StorageError::Conflict(
                    "custom metadata definition or owner changed while plugin update was undone"
                        .into(),
                )
            })?;
        if current != undo.before {
            return Err(StorageError::Conflict(
                "custom metadata changed after plugin Undo; Redo was refused to preserve that edit"
                    .into(),
            )
            .into());
        }
        match &undo.after {
            Some(value) => self.set_custom_field_for_owner(undo.owner, undo.field, value)?,
            None => self.clear_custom_field_for_owner(undo.owner, undo.field)?,
        }
        if let Some(current) = self.last_plugin_custom_metadata.as_mut() {
            current.applied = true;
        }
        Ok(true)
    }
    pub fn list_scene_custom_field_sort_values(
        &self,
        field: FieldId,
    ) -> Result<Vec<(SceneId, Option<FieldValue>)>> {
        Ok(self.store.list_scene_custom_field_sort_values(field)?)
    }
    pub fn set_custom_field(
        &mut self,
        scene: SceneId,
        field: FieldId,
        value: &FieldValue,
    ) -> Result<()> {
        Ok(self.store.set_custom_field(scene, field, value)?)
    }
    pub fn set_custom_field_for_scenes(
        &mut self,
        scenes: &[SceneId],
        field: FieldId,
        value: &FieldValue,
    ) -> Result<()> {
        Ok(self
            .store
            .set_custom_field_for_scenes(scenes, field, value)?)
    }
    pub fn clear_custom_field(&mut self, scene: SceneId, field: FieldId) -> Result<()> {
        Ok(self.store.clear_custom_field(scene, field)?)
    }
    pub fn clear_custom_field_for_scenes(
        &mut self,
        scenes: &[SceneId],
        field: FieldId,
    ) -> Result<()> {
        Ok(self.store.clear_custom_field_for_scenes(scenes, field)?)
    }
    pub fn filter_scenes_by_custom_field(
        &self,
        field: FieldId,
        value: &FieldValue,
    ) -> Result<Vec<SceneId>> {
        Ok(self.store.filter_scenes_by_custom_field(field, value)?)
    }
    pub fn effective_scene_word_count_policy(&self, id: SceneId) -> Result<WordCountPolicy> {
        Ok(self.store.effective_scene_word_count_policy(id)?)
    }
    pub fn get_scene_metadata(&self, id: SceneId) -> Result<Scene> {
        Ok(self.store.get_scene_metadata(id)?)
    }
    pub fn save_scene_text(
        &mut self,
        id: SceneId,
        expected_hash: Option<&str>,
        text: &str,
    ) -> Result<String> {
        Ok(self.store.save_text(id, expected_hash, text)?)
    }
    /// Apply a single explicit editor suggestion to a scene only if the source
    /// revision and selected passage still match the values shown to the author.
    /// The replacement is persisted through the normal journalled save path.
    pub fn apply_scene_text_suggestion(
        &mut self,
        id: SceneId,
        expected_hash: &str,
        byte_range: std::ops::Range<usize>,
        expected_text: &str,
        replacement: &str,
    ) -> Result<String> {
        let (mut text, current_hash) = self.load_scene_text(id)?;
        if current_hash != expected_hash {
            return Err(StorageError::Conflict(
                "suggestion is stale because the manuscript changed after analysis".into(),
            )
            .into());
        }
        if byte_range.start > byte_range.end
            || byte_range.end > text.len()
            || !text.is_char_boundary(byte_range.start)
            || !text.is_char_boundary(byte_range.end)
        {
            return Err(AppError::Domain(
                "suggestion range is not a valid UTF-8 byte range".into(),
            ));
        }
        if &text[byte_range.clone()] != expected_text {
            return Err(StorageError::Conflict(
                "suggestion is stale because the selected passage no longer matches".into(),
            )
            .into());
        }
        text.replace_range(byte_range, replacement);
        self.save_scene_text(id, Some(expected_hash), &text)
    }
    /// Apply an explicit proofreading suggestion to structural-container prose
    /// only when its saved revision and exact source passage still match.
    pub fn apply_content_unit_text_suggestion(
        &mut self,
        id: ContentUnitId,
        expected_hash: &str,
        byte_range: std::ops::Range<usize>,
        expected_text: &str,
        replacement: &str,
    ) -> Result<String> {
        let (mut text, current_hash) = self.load_content_unit_text(id)?;
        if current_hash != expected_hash {
            return Err(StorageError::Conflict(
                "suggestion is stale because the manuscript changed after analysis".into(),
            )
            .into());
        }
        if byte_range.start > byte_range.end
            || byte_range.end > text.len()
            || !text.is_char_boundary(byte_range.start)
            || !text.is_char_boundary(byte_range.end)
        {
            return Err(AppError::Domain(
                "suggestion range is not a valid UTF-8 byte range".into(),
            ));
        }
        if &text[byte_range.clone()] != expected_text {
            return Err(StorageError::Conflict(
                "suggestion is stale because the selected passage no longer matches".into(),
            )
            .into());
        }
        text.replace_range(byte_range, replacement);
        self.save_content_unit_text(id, Some(expected_hash), &text)
    }
    pub fn create_story_object(&mut self, name: &str, description: &str) -> Result<StoryObjectId> {
        Ok(self.store.create_story_object(name, description)?)
    }
    pub fn list_story_objects(&self) -> Result<Vec<story_storage::StoryObjectRecord>> {
        Ok(self.store.list_story_objects()?)
    }
    pub fn list_scene_mentions(
        &self,
        scene: SceneId,
    ) -> Result<Vec<story_storage::DetectedMentionRecord>> {
        Ok(self.store.list_scene_mentions(scene)?)
    }
    pub fn confirmed_entity_mention_appearances(
        &self,
        kind: MentionEntityKind,
        entity_id: &str,
    ) -> Result<Vec<EntityMentionAppearance>> {
        let mut appearances = Vec::new();
        for scene in self.store.list_scenes(false)? {
            for mention in self.store.list_scene_mentions(scene.scene.id)? {
                if mention.state == "confirmed"
                    && mention.entity_kind.as_deref() == Some(kind.as_str())
                    && mention.entity_id.as_deref() == Some(entity_id)
                {
                    appearances.push(EntityMentionAppearance {
                        scene_id: scene.scene.id,
                        scene_title: scene.scene.title.clone(),
                        mention,
                    });
                }
            }
        }
        Ok(appearances)
    }

    pub fn reindex_scene_mentions(&mut self, scene: SceneId, text: &str, hash: &str) -> Result<()> {
        Ok(self.store.reindex_scene_mentions(scene, text, hash)?)
    }
    pub fn confirm_scene_mention(
        &mut self,
        mention: MentionId,
        kind: MentionEntityKind,
        entity_id: &str,
    ) -> Result<()> {
        Ok(self.store.confirm_scene_mention(mention, kind, entity_id)?)
    }
    pub fn dismiss_scene_mention(&mut self, mention: MentionId) -> Result<()> {
        Ok(self.store.dismiss_scene_mention(mention)?)
    }
    pub fn create_personal_comment(
        &mut self,
        scene: SceneId,
        start: u64,
        end: u64,
        quote: &str,
        body: &str,
    ) -> Result<PersonalCommentId> {
        Ok(self
            .store
            .create_personal_comment(scene, start, end, quote, body)?)
    }
    pub fn create_assembly(&mut self, title: &str) -> Result<AssemblyId> {
        Ok(self.store.create_assembly(title)?)
    }

    pub fn create_assembly_draft(&mut self, assembly: AssemblyId) -> Result<AssemblyDraft> {
        Ok(self.store.create_assembly_draft(assembly)?)
    }

    pub fn load_assembly_draft(&self, id: AssemblyDraftId) -> Result<AssemblyDraft> {
        Ok(self.store.load_assembly_draft(id)?)
    }

    pub fn save_assembly_draft(&mut self, id: AssemblyDraftId) -> Result<()> {
        self.store.save_assembly_draft(id)?;
        Ok(())
    }

    pub fn list_assembly_drafts(&self) -> Result<Vec<AssemblyDraft>> {
        Ok(self.store.list_assembly_drafts()?)
    }

    pub fn update_assembly_draft_item(
        &mut self,
        draft: AssemblyDraftId,
        scene: SceneId,
        text: &str,
    ) -> Result<()> {
        Ok(self.store.update_assembly_draft_item(draft, scene, text)?)
    }

    pub fn replace_assembly_draft_items(
        &mut self,
        draft: AssemblyDraftId,
        items: &[(SceneId, String)],
    ) -> Result<()> {
        Ok(self.store.replace_assembly_draft_items(draft, items)?)
    }

    pub fn validate_assembly_draft_items(
        &self,
        draft: AssemblyDraftId,
        items: &[(SceneId, String)],
    ) -> Result<()> {
        Ok(self.store.validate_assembly_draft_items(draft, items)?)
    }

    pub fn commit_assembly_draft(&mut self, draft: AssemblyDraftId) -> Result<()> {
        Ok(self.store.commit_assembly_draft(draft)?)
    }

    pub fn create_planning_board(&mut self, title: &str) -> Result<PlanningBoardId> {
        Ok(self.store.create_planning_board(title)?)
    }

    pub fn list_planning_boards(&self) -> Result<Vec<story_storage::PlanningBoardSummary>> {
        Ok(self.store.list_planning_boards()?)
    }

    pub fn save_story_bible_template(&self, template: &StoryBibleTemplate) -> Result<()> {
        Ok(self.store.save_story_bible_template(template)?)
    }

    pub fn list_story_bible_templates(&self) -> Result<Vec<StoryBibleTemplate>> {
        Ok(self.store.list_story_bible_templates()?)
    }

    pub fn load_story_bible_template(
        &self,
        id: StoryBibleTemplateId,
    ) -> Result<StoryBibleTemplate> {
        Ok(self.store.load_story_bible_template(id)?)
    }

    pub fn save_story_bible_profile(&mut self, profile: &StoryBibleProfile) -> Result<()> {
        Ok(self.store.save_story_bible_profile(profile)?)
    }

    pub fn load_story_bible_profile(
        &self,
        kind: StoryBibleEntityKind,
        id: &str,
    ) -> Result<StoryBibleProfile> {
        Ok(self.store.load_story_bible_profile(kind, id)?)
    }

    pub fn add_planning_board_item(
        &mut self,
        board: PlanningBoardId,
        kind: &str,
        entity_id: &str,
        x: f64,
        y: f64,
        note: &str,
    ) -> Result<PlanningBoardItemId> {
        Ok(self
            .store
            .add_planning_board_item(board, kind, entity_id, x, y, note)?)
    }

    pub fn list_planning_board_items(
        &self,
        board: PlanningBoardId,
    ) -> Result<Vec<story_storage::PlanningBoardItemRecord>> {
        Ok(self.store.list_planning_board_items(board)?)
    }

    pub fn list_planning_board_connectors(
        &self,
        board: PlanningBoardId,
    ) -> Result<Vec<story_storage::PlanningBoardConnectorRecord>> {
        Ok(self.store.list_planning_board_connectors(board)?)
    }

    pub fn planning_board_svg(&self, board: PlanningBoardId) -> Result<String> {
        let summary = self
            .list_planning_boards()?
            .into_iter()
            .find(|item| item.id == board)
            .ok_or_else(|| StorageError::NotFound(board.to_string()))?;
        let items = self.list_planning_board_items(board)?;
        let connectors = self.list_planning_board_connectors(board)?;
        if items.iter().any(|item| {
            [item.x, item.y, item.width, item.height]
                .iter()
                .any(|v| !v.is_finite() || v.abs() > 1.0e9)
        }) {
            return Err(StorageError::Invalid(
                "planning board coordinates exceed the SVG export range".into(),
            )
            .into());
        }
        let min_x = items.iter().map(|item| item.x).fold(0.0_f64, f64::min) - 12.0;
        let min_y = items.iter().map(|item| item.y).fold(0.0_f64, f64::min) - 12.0;
        let max_x = items
            .iter()
            .map(|item| item.x + item.width)
            .fold(240.0_f64, f64::max)
            + 12.0;
        let max_y = items
            .iter()
            .map(|item| item.y + item.height)
            .fold(160.0_f64, f64::max)
            + 12.0;
        let width = max_x - min_x;
        let height = max_y - min_y;
        if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
            return Err(StorageError::Invalid(
                "planning board dimensions cannot be rendered".into(),
            )
            .into());
        }
        let positions = items
            .iter()
            .map(|item| (item.id, item))
            .collect::<std::collections::HashMap<_, _>>();
        let mut svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{min_x} {min_y} {width} {height}\" role=\"img\" aria-label=\"{}\">\n<title>{}</title>\n<rect x=\"{min_x}\" y=\"{min_y}\" width=\"{width}\" height=\"{height}\" fill=\"white\"/>\n",
            escape_svg_text(&summary.title),
            escape_svg_text(&summary.title)
        );
        for connector in connectors {
            let source = positions
                .get(&connector.source_item_id)
                .ok_or_else(|| StorageError::Invalid("board connector source is missing".into()))?;
            let target = positions
                .get(&connector.target_item_id)
                .ok_or_else(|| StorageError::Invalid("board connector target is missing".into()))?;
            let (sx, sy) = (
                source.x + source.width / 2.0,
                source.y + source.height / 2.0,
            );
            let (tx, ty) = (
                target.x + target.width / 2.0,
                target.y + target.height / 2.0,
            );
            svg.push_str(&format!("<line x1=\"{sx}\" y1=\"{sy}\" x2=\"{tx}\" y2=\"{ty}\" stroke=\"#64748b\" stroke-width=\"0.8\" marker-end=\"url(#arrow)\"/>\n"));
            if !connector.label.is_empty() {
                svg.push_str(&format!(
                    "<text x=\"{}\" y=\"{}\" font-size=\"3\" fill=\"#334155\">{}</text>\n",
                    (sx + tx) / 2.0,
                    (sy + ty) / 2.0 - 1.0,
                    escape_svg_text(&connector.label)
                ));
            }
        }
        svg.push_str("<defs><marker id=\"arrow\" markerWidth=\"6\" markerHeight=\"6\" refX=\"5\" refY=\"3\" orient=\"auto\"><path d=\"M0,0 L6,3 L0,6 z\" fill=\"#64748b\"/></marker></defs>\n");
        for item in items {
            svg.push_str(&format!("<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"1.5\" fill=\"#f8fafc\" stroke=\"#334155\" stroke-width=\"0.6\"/>\n", item.x, item.y, item.width, item.height));
            let title = format!("{} · {}", item.entity_kind, item.entity_id);
            svg.push_str(&format!(
                "<text x=\"{}\" y=\"{}\" font-size=\"3.2\" font-weight=\"bold\">{}</text>\n",
                item.x + 2.0,
                item.y + 3.8,
                escape_svg_text(&title)
            ));
            for (index, line) in item.note.lines().take(3).enumerate() {
                svg.push_str(&format!(
                    "<text x=\"{}\" y=\"{}\" font-size=\"2.8\">{}</text>\n",
                    item.x + 2.0,
                    item.y + 7.5 + index as f64 * 3.4,
                    escape_svg_text(line)
                ));
            }
        }
        svg.push_str("</svg>\n");
        Ok(svg)
    }

    pub fn move_planning_board_item(
        &mut self,
        item: PlanningBoardItemId,
        x: f64,
        y: f64,
    ) -> Result<()> {
        Ok(self.store.move_planning_board_item(item, x, y)?)
    }
    pub fn resize_planning_board_item(
        &mut self,
        item: PlanningBoardItemId,
        width: f64,
        height: f64,
    ) -> Result<()> {
        Ok(self.store.resize_planning_board_item(item, width, height)?)
    }

    pub fn connect_planning_board_items(
        &mut self,
        board: PlanningBoardId,
        source: PlanningBoardItemId,
        target: PlanningBoardItemId,
        label: &str,
    ) -> Result<PlanningBoardConnectorId> {
        Ok(self
            .store
            .connect_planning_board_items(board, source, target, label)?)
    }
    pub fn list_assemblies(&self) -> Result<Vec<story_storage::AssemblySummary>> {
        Ok(self.store.list_assemblies()?)
    }
    pub fn list_assembly_items(
        &self,
        assembly: AssemblyId,
    ) -> Result<Vec<story_storage::AssemblyItemRecord>> {
        Ok(self.store.list_assembly_items(assembly)?)
    }
    pub fn add_assembly_scene(
        &mut self,
        assembly: AssemblyId,
        scene: SceneId,
        position: u32,
    ) -> Result<AssemblyItemId> {
        Ok(self.store.add_assembly_scene(assembly, scene, position)?)
    }
    pub fn add_assembly_content_unit(
        &mut self,
        assembly: AssemblyId,
        content: ContentUnitId,
        position: u32,
    ) -> Result<AssemblyItemId> {
        Ok(self
            .store
            .add_assembly_content_unit(assembly, content, position)?)
    }
    pub fn move_assembly_item(
        &mut self,
        assembly: AssemblyId,
        item: AssemblyItemId,
        position: u32,
    ) -> Result<()> {
        Ok(self.store.move_assembly_item(assembly, item, position)?)
    }
    pub fn set_assembly_item_included(
        &mut self,
        item: AssemblyItemId,
        included: bool,
    ) -> Result<()> {
        Ok(self.store.set_assembly_item_included(item, included)?)
    }
    pub fn compile_assembly_ir(&self, assembly: AssemblyId) -> Result<story_document::CompileIr> {
        let assembly_record = self
            .store
            .list_assemblies()?
            .into_iter()
            .find(|item| item.id == assembly)
            .ok_or_else(|| StorageError::NotFound(assembly.to_string()))?;
        let project = self.get_project()?;
        let mut ir = story_document::CompileIr::new(&assembly_record.title);
        ir.author = (!project.author.trim().is_empty()).then_some(project.author.clone());
        ir.language_code = Some(project.language_code.clone());
        let nodes = self
            .store
            .list_structural_nodes()?
            .into_iter()
            .map(|node| {
                (
                    node.id.to_string(),
                    (
                        node.parent_id.map(|id| id.to_string()),
                        match node.kind.as_str() {
                            "section" => story_document::StructuralKind::Section,
                            "chapter" => story_document::StructuralKind::Chapter,
                            _ => story_document::StructuralKind::Group,
                        },
                        node.title,
                    ),
                )
            })
            .collect::<std::collections::BTreeMap<_, _>>();
        let mut inserted_groups = std::collections::BTreeSet::new();
        fn add_ancestors(
            ir: &mut story_document::CompileIr,
            nodes: &std::collections::BTreeMap<
                String,
                (Option<String>, story_document::StructuralKind, String),
            >,
            inserted_groups: &mut std::collections::BTreeSet<String>,
            parent: Option<String>,
        ) -> Option<String> {
            let mut path = Vec::new();
            let mut cursor = parent;
            while let Some(id) = cursor {
                let node = nodes.get(&id)?;
                path.push((id.clone(), node.0.clone(), node.1, node.2.clone()));
                cursor = node.0.clone();
            }
            path.reverse();
            for (id, parent_id, kind, title) in &path {
                if inserted_groups.insert(id.clone()) {
                    ir.push_group(story_document::CompileGroup {
                        id: id.clone(),
                        parent_id: parent_id.clone(),
                        kind: *kind,
                        title: title.clone(),
                    });
                }
            }
            path.last().map(|(id, _, _, _)| id.clone())
        }
        for item in self.store.list_assembly_items(assembly)? {
            if !item.included {
                continue;
            }
            let (kind, title, language_code, source_id, text, group_parent) = if let Some(scene) =
                item.scene_id
            {
                let row = self.store.get_scene(scene)?;
                let (text, _) = self.store.load_text(scene)?;
                let language_code = Some(row.scene.effective_language_code(&project).to_owned());
                (
                    story_document::ContentUnitKind::Scene,
                    row.scene.title,
                    language_code,
                    scene.to_string(),
                    text,
                    row.chapter_id.map(|id| id.to_string()),
                )
            } else if let Some(content) = item.content_unit_id {
                let row = self.store.get_content_unit(content)?;
                let (text, _) = self.store.load_content_unit_text(content)?;
                let kind = match row.kind {
                    ContentUnitKind::FrontMatter => story_document::ContentUnitKind::FrontMatter,
                    ContentUnitKind::SectionBody => story_document::ContentUnitKind::SectionBody,
                    ContentUnitKind::ChapterBody => story_document::ContentUnitKind::ChapterBody,
                    ContentUnitKind::BackMatter => story_document::ContentUnitKind::BackMatter,
                };
                let language_code = Some(row.effective_language_code(&project).to_owned());
                (
                    kind,
                    row.title,
                    language_code,
                    content.to_string(),
                    text,
                    row.parent_id.map(|id| id.to_string()),
                )
            } else {
                return Err(AppError::Domain(
                    "assembly item has no source entity".into(),
                ));
            };
            let group_parent = add_ancestors(&mut ir, &nodes, &mut inserted_groups, group_parent);
            ir.push(story_document::CompileUnit {
                id: item.id.to_string(),
                parent_id: group_parent,
                kind,
                title,
                language_code,
                segments: vec![story_document::CompileSegment::new(source_id, text)],
            });
        }
        if !ir.validate() {
            return Err(AppError::Domain(
                "assembly produced invalid Compile IR".into(),
            ));
        }
        Ok(ir)
    }

    pub fn compile_assembly_markdown(&self, assembly: AssemblyId) -> Result<String> {
        let ir = self.compile_assembly_ir(assembly)?;
        let title = ir.title.clone();
        let language = ir.language_code.clone();
        let (content, _) = ir.render_markdown();
        if let Some(language) = language {
            let metadata = format!("---\nlang: {language}\n---\n\n");
            let body = content.strip_prefix(&metadata).unwrap_or(&content);
            Ok(format!("{metadata}# {title}\n\n{body}"))
        } else {
            Ok(format!("# {title}\n\n{content}"))
        }
    }
    pub fn list_scene_comments(
        &self,
        scene: SceneId,
    ) -> Result<Vec<story_storage::PersonalCommentRecord>> {
        Ok(self.store.list_scene_comments(scene)?)
    }
    pub fn set_personal_comment_state(
        &mut self,
        comment: PersonalCommentId,
        state: &str,
    ) -> Result<()> {
        Ok(self.store.set_personal_comment_state(comment, state)?)
    }
    pub fn create_scratchpad_note(&mut self, title: &str, body: &str) -> Result<ScratchpadId> {
        Ok(self.store.create_scratchpad_note(title, body)?)
    }
    pub fn list_scratchpad_notes(&self, include_archived: bool) -> Result<Vec<ScratchpadNote>> {
        Ok(self.store.list_scratchpad_notes(include_archived)?)
    }
    pub fn update_scratchpad_note(
        &mut self,
        id: ScratchpadId,
        title: &str,
        body: &str,
        pinned: bool,
    ) -> Result<()> {
        Ok(self.store.update_scratchpad_note(id, title, body, pinned)?)
    }
    pub fn promote_scratchpad_note(
        &mut self,
        id: ScratchpadId,
        destination_kind: &str,
        destination_id: &str,
    ) -> Result<()> {
        Ok(self
            .store
            .promote_scratchpad_note(id, destination_kind, destination_id)?)
    }
    pub fn load_scene_text(&self, id: SceneId) -> Result<(String, String)> {
        Ok(self.store.load_text(id)?)
    }
    pub fn read_external_scene_text(&self, id: SceneId) -> Result<(String, String)> {
        Ok(self.store.read_external_scene_text(id)?)
    }
    pub fn accept_external_scene_text(
        &mut self,
        id: SceneId,
        expected_project_hash: &str,
        expected_external_hash: &str,
    ) -> Result<(String, String)> {
        Ok(self.store.accept_external_scene_text(
            id,
            expected_project_hash,
            expected_external_hash,
        )?)
    }
    pub fn validate_project(&self) -> Result<()> {
        Ok(self.store.validate()?)
    }
    pub fn recover_pending_writes(&mut self) -> Result<usize> {
        Ok(self.store.recover_pending_writes()?.len())
    }
    pub fn pending_conflicts(&self) -> Result<u32> {
        Ok(self.store.pending_conflicts()?)
    }
    pub fn list_recovery_conflicts(&self) -> Result<Vec<story_storage::RecoveryConflict>> {
        Ok(self.store.list_recovery_conflicts()?)
    }
    pub fn list_content_unit_recovery_conflicts(
        &self,
    ) -> Result<Vec<story_storage::ContentUnitRecoveryConflict>> {
        Ok(self.store.list_content_unit_recovery_conflicts()?)
    }
    pub fn backup_project(&mut self, destination: impl AsRef<Path>) -> Result<()> {
        Ok(self.store.backup_to(destination)?)
    }
    pub fn backup_project_archive(&mut self, destination: impl AsRef<Path>) -> Result<()> {
        Ok(self.store.backup_archive_to(destination)?)
    }
    pub fn restore_project_archive(
        archive: impl AsRef<Path>,
        destination: impl AsRef<Path>,
    ) -> Result<()> {
        Ok(ProjectStore::restore_archive_to(archive, destination)?)
    }
    pub fn restore_git_snapshot(
        project: impl AsRef<Path>,
        commit: &str,
        destination: impl AsRef<Path>,
    ) -> Result<Vec<std::path::PathBuf>> {
        let destination = destination.as_ref();
        if destination.exists() {
            return Err(AppError::Domain(
                "Git restore destination already exists".into(),
            ));
        }
        let stage =
            destination.with_extension(format!("writers-ide-stage-{}", uuid::Uuid::new_v4()));
        let result = (|| {
            let files = story_git::GitHistory::open_existing(project)?
                .restore_files_to_new_directory(commit, &stage)?;
            ProjectStore::restore_metadata_snapshot(&stage)?;
            std::fs::rename(&stage, destination).map_err(story_storage::StorageError::from)?;
            if let Some(parent) = destination.parent() {
                std::fs::File::open(parent)
                    .and_then(|directory| directory.sync_all())
                    .map_err(story_storage::StorageError::from)?;
            }
            Ok(files)
        })();
        if result.is_err() {
            let _ = std::fs::remove_dir_all(&stage);
        }
        result
    }

    /// Builds an isolated, validated restore candidate and reports the tracked
    /// file changes without mutating the current project or Git history.
    pub fn preview_git_restore(&self, commit: &str) -> Result<story_git::GitRestorePreview> {
        let history = story_git::GitHistory::open_existing(self.store.project_root())?;
        let preview = history.restore_preview(commit)?;
        let temporary = tempfile::tempdir().map_err(|error| {
            AppError::Domain(format!("create Git restore preview workspace: {error}"))
        })?;
        let restored_path = temporary.path().join("restored-project");
        Self::restore_git_snapshot(
            self.store.project_root(),
            &preview.commit_id,
            &restored_path,
        )?;
        let restored = Self::open_project(&restored_path)?;
        if restored.get_project()?.id != self.get_project()?.id {
            return Err(AppError::Domain(
                "selected Git snapshot belongs to a different project".into(),
            ));
        }
        Ok(preview)
    }

    /// Restores committed project files in place with an optimistic, recoverable
    /// file-set transaction. A current-state safety snapshot is taken first.
    pub fn restore_git_snapshot_in_place(
        &mut self,
        commit: &str,
    ) -> Result<story_git::GitRestorePreview> {
        let project_id = self.get_project()?.id;
        let preview = self.preview_git_restore(commit)?;
        self.git_snapshot(&format!("Safety snapshot before restore {commit}"))?;
        let history = story_git::GitHistory::open_existing(self.store.project_root())?;
        let temporary = tempfile::tempdir().map_err(|error| {
            AppError::Domain(format!("create Git restore staging workspace: {error}"))
        })?;
        let restored_path = temporary.path().join("restored-project");
        Self::restore_git_snapshot(
            self.store.project_root(),
            &preview.commit_id,
            &restored_path,
        )?;
        let restored = Self::open_project(&restored_path)?;
        if restored.get_project()?.id != project_id {
            return Err(AppError::Domain(
                "selected Git snapshot belongs to a different project".into(),
            ));
        }
        let historical_paths = history.tracked_paths(&preview.commit_id)?;
        let current_head = history
            .history(1)?
            .into_iter()
            .next()
            .ok_or_else(|| AppError::Domain("project has no Git history to restore".into()))?;
        let current_paths = history.tracked_paths(&current_head.id)?;
        let mut paths = std::collections::BTreeSet::new();
        paths.extend(historical_paths.iter().cloned());
        paths.extend(current_paths);
        let mut changes = Vec::new();
        for relative in paths {
            let contents = if historical_paths.binary_search(&relative).is_ok() {
                Some(
                    std::fs::read(restored_path.join(&relative)).map_err(|error| {
                        AppError::Domain(format!(
                            "read staged Git restore file {relative:?}: {error}"
                        ))
                    })?,
                )
            } else {
                None
            };
            changes.push(story_storage::GitRestoreFile {
                relative_path: relative,
                contents,
            });
        }
        changes.push(story_storage::GitRestoreFile {
            relative_path: "story.db".into(),
            contents: Some(
                std::fs::read(restored_path.join("story.db")).map_err(|error| {
                    AppError::Domain(format!("read staged historical SQLite database: {error}"))
                })?,
            ),
        });
        self.store.restore_git_files(&changes)?;
        self.validate_project()?;
        if self.get_project()?.id != project_id {
            return Err(AppError::Domain(
                "restored project identity changed unexpectedly".into(),
            ));
        }
        Ok(preview)
    }

    /// Recreate an archived or deleted scene from a committed project
    /// snapshot. A fresh ID prevents stale links or ID collisions from being
    /// silently reattached to the restored document.
    pub fn restore_deleted_scene_as_new(
        &mut self,
        commit: &str,
        historical_scene: SceneId,
        destination_parent: NodeId,
        position: u32,
    ) -> Result<SceneId> {
        if self
            .store
            .list_scenes(false)?
            .iter()
            .any(|record| record.scene.id == historical_scene)
        {
            return Err(AppError::Domain("an active scene with this identity still exists; use the existing scene restore workflow".into()));
        }
        if !self
            .store
            .list_structural_nodes()?
            .iter()
            .any(|node| node.id == destination_parent && !node.archived)
        {
            return Err(AppError::Domain(
                "deleted-scene restore destination must be an active outline item".into(),
            ));
        }
        let temporary = tempfile::tempdir().map_err(|error| {
            AppError::Domain(format!("create historical restore workspace: {error}"))
        })?;
        let historical_path = temporary.path().join("historical-project");
        Self::restore_git_snapshot(self.store.project_root(), commit, &historical_path)?;
        let historical = Self::open_project(&historical_path)?;
        let source = historical.get_scene(historical_scene)?;
        let (text, _) = historical.load_scene_text(historical_scene)?;
        self.git_snapshot(&format!(
            "Before recovering deleted scene {}",
            source.scene.title
        ))?;
        let restored = self.create_scene(destination_parent, &source.scene.title, position)?;
        let mut metadata = source.scene;
        metadata.id = restored;
        metadata.archived = false;
        if metadata
            .pov_character
            .is_some_and(|id| self.get_character(id).is_err())
        {
            metadata.pov_character = None;
        }
        if metadata
            .start_location
            .is_some_and(|id| self.get_location(id).is_err())
        {
            metadata.start_location = None;
        }
        if metadata
            .end_location
            .is_some_and(|id| self.get_location(id).is_err())
        {
            metadata.end_location = None;
        }
        let result = (|| {
            self.update_scene_metadata(&metadata)?;
            let (_, expected) = self.load_scene_text(restored)?;
            self.save_scene_text(restored, Some(&expected), &text)?;
            Ok::<(), AppError>(())
        })();
        if let Err(error) = result {
            let _ = self.archive_scene(restored);
            return Err(error);
        }
        Ok(restored)
    }

    /// Reactivates an archived scene under its original UUID when the historical
    /// chapter still exists. Prose is restored through the normal durable write
    /// journal and current state is snapshotted first.
    pub fn restore_archived_scene_from_git(
        &mut self,
        commit: &str,
        scene_id: SceneId,
    ) -> Result<()> {
        let current = self.get_scene(scene_id)?;
        if !current.scene.archived {
            return Err(AppError::Domain(
                "selected scene is not archived; use the scene revision restore workflow".into(),
            ));
        }
        let project_id = self.get_project()?.id;
        let temporary = tempfile::tempdir().map_err(|error| {
            AppError::Domain(format!("create historical restore workspace: {error}"))
        })?;
        let historical_path = temporary.path().join("historical-project");
        Self::restore_git_snapshot(self.store.project_root(), commit, &historical_path)?;
        let historical = Self::open_project(&historical_path)?;
        if historical.get_project()?.id != project_id {
            return Err(AppError::Domain(
                "historical snapshot belongs to a different project".into(),
            ));
        }
        let source = historical.get_scene(scene_id)?;
        if source.scene.archived {
            return Err(AppError::Domain(
                "selected snapshot contains the scene only in archived state".into(),
            ));
        }
        let parent = source.chapter_id.ok_or_else(|| {
            AppError::Domain("historical scene has no outline parent to restore".into())
        })?;
        let position = source.position.ok_or_else(|| {
            AppError::Domain("historical scene has no manuscript position to restore".into())
        })?;
        if !self
            .list_structural_nodes()?
            .iter()
            .any(|node| node.id == parent && !node.archived)
        {
            return Err(AppError::Domain(
                "historical scene parent no longer exists; use Recover Deleted Scene as New and choose an active outline item".into(),
            ));
        }
        let (text, _) = historical.load_scene_text(scene_id)?;
        let (current_text, current_hash) = self.load_scene_text(scene_id)?;
        self.git_snapshot(&format!(
            "Before restoring archived scene {}",
            source.scene.title
        ))?;
        let restored_hash = self.save_scene_text(scene_id, Some(&current_hash), &text)?;
        let result = (|| {
            self.move_scene(scene_id, parent, position)?;
            let mut metadata = source.scene;
            metadata.archived = false;
            self.update_scene_metadata(&metadata)?;
            Ok::<(), AppError>(())
        })();
        if let Err(error) = result {
            if current_text != text
                && let Err(rollback) =
                    self.save_scene_text(scene_id, Some(&restored_hash), &current_text)
            {
                return Err(AppError::Domain(format!(
                    "scene restore failed ({error}); prose rollback also needs attention ({rollback})"
                )));
            }
            if let (Some(old_chapter), Some(old_position)) = (current.chapter_id, current.position)
                && let Err(rollback) = self.move_scene(scene_id, old_chapter, old_position)
            {
                return Err(AppError::Domain(format!(
                    "scene restore failed ({error}); placement rollback also needs attention ({rollback})"
                )));
            }
            if let Err(rollback) = self.update_scene_metadata(&current.scene) {
                return Err(AppError::Domain(format!(
                    "scene restore failed ({error}); metadata rollback also needs attention ({rollback})"
                )));
            }
            return Err(error);
        }
        Ok(())
    }

    pub fn git_snapshot(&mut self, label: &str) -> Result<Option<String>> {
        let author = self.get_project()?.author;
        Ok(self.store.with_git_snapshot_barrier(|root| {
            story_git::GitHistory::open(root)
                .and_then(|git| git.snapshot(label, &author))
                .map_err(|e| e.to_string())
        })?)
    }

    pub fn add_git_remote(&self, name: &str, url: &str) -> Result<()> {
        story_git::GitHistory::open_existing(self.store.project_root())?.add_remote(name, url)?;
        Ok(())
    }

    pub fn git_remotes(&self) -> Result<Vec<story_git::GitRemote>> {
        Ok(story_git::GitHistory::open_existing(self.store.project_root())?.remotes()?)
    }

    /// Snapshot current canonical files, then push the selected branch using
    /// Git's normal non-forced push semantics. Existing credentials are
    /// delegated to Git; credentials in remote URLs are rejected by story-git.
    pub fn back_up_git_branch(&mut self, remote: &str, branch: &str) -> Result<String> {
        self.git_snapshot("Before explicit remote backup")?;
        let history = story_git::GitHistory::open_existing(self.store.project_root())?;
        if history.current_branch()? != branch {
            return Err(AppError::Domain(format!(
                "current branch is not {branch}; refusing to push a different branch"
            )));
        }
        let commit = history.head_commit()?;
        history.push_branch(remote, branch)?;
        Ok(commit)
    }

    /// Fetch and apply a remote branch only when it is a fast-forward of the
    /// current branch. Divergent histories are left fetched but unapplied for
    /// explicit conflict inspection. The local safety snapshot is committed
    /// before contacting the remote.
    pub fn retrieve_git_branch(&mut self, remote: &str, branch: &str) -> Result<String> {
        self.git_snapshot("Safety snapshot before remote retrieval")?;
        let history = story_git::GitHistory::open_existing(self.store.project_root())?;
        let current_branch = history.current_branch()?;
        if current_branch != branch {
            return Err(AppError::Domain(format!(
                "current branch is {current_branch}; switch to {branch} before retrieving"
            )));
        }
        let current = history.head_commit()?;
        let fetched = history.fetch_branch(remote, branch)?;
        if fetched == current {
            return Ok(fetched);
        }
        if !history.is_ancestor(&current, &fetched)? {
            return Err(AppError::Domain(format!(
                "remote branch {remote}/{branch} diverges from local history; it was fetched but not applied"
            )));
        }

        self.restore_git_snapshot_in_place(&fetched)?;
        history.fast_forward_ref_to(&fetched, &current)?;
        Ok(fetched)
    }

    pub fn set_git_auto_snapshot_interval(&self, minutes: Option<u32>) -> Result<()> {
        let mut policy = story_git::load_auto_snapshot_policy(self.store.project_root())?;
        policy.set_interval(minutes)?;
        story_git::save_auto_snapshot_policy(self.store.project_root(), &policy)?;
        Ok(())
    }
    pub fn set_git_snapshot_on_exit(&self, enabled: bool) -> Result<()> {
        let mut policy = story_git::load_auto_snapshot_policy(self.store.project_root())?;
        policy.snapshot_on_exit = enabled;
        story_git::save_auto_snapshot_policy(self.store.project_root(), &policy)?;
        Ok(())
    }
    /// Create an interval snapshot when due. `now_unix` is injectable for deterministic tests.
    pub fn git_auto_snapshot_if_due(&mut self, now_unix: i64) -> Result<Option<String>> {
        let mut policy = story_git::load_auto_snapshot_policy(self.store.project_root())?;
        if !policy.due(now_unix) {
            return Ok(None);
        }
        let result = self.git_snapshot("Automatic project snapshot")?;
        policy.record_check(now_unix);
        story_git::save_auto_snapshot_policy(self.store.project_root(), &policy)?;
        Ok(result)
    }
    /// Snapshot persisted project state on orderly application exit when enabled.
    pub fn git_auto_snapshot_on_exit(&mut self) -> Result<Option<String>> {
        let policy = story_git::load_auto_snapshot_policy(self.store.project_root())?;
        if !policy.snapshot_on_exit {
            return Ok(None);
        }
        self.git_snapshot("Automatic project snapshot on exit")
    }
    /// Restore one scene's prose from a local Git commit through the normal
    /// optimistic write journal. Current project state is snapshotted first.
    pub fn restore_scene_from_git(&mut self, commit: &str, scene: SceneId) -> Result<String> {
        let relative_path = self.store.scene_content_relative_path(scene)?;
        let relative_path = relative_path
            .to_str()
            .ok_or_else(|| AppError::Domain("scene manuscript path is not UTF-8".into()))?;
        let historical = story_git::GitHistory::open_existing(self.store.project_root())?
            .read_file_at(commit, relative_path)?;
        let historical = String::from_utf8(historical)
            .map_err(|_| AppError::Domain("historical scene text is not UTF-8".into()))?;
        let (current, expected_hash) = self.load_scene_text(scene)?;
        if current == historical {
            return Ok(expected_hash);
        }
        let title = self.get_scene(scene)?.scene.title;
        self.git_snapshot(&format!("Before restoring scene {title} from {commit}"))?;
        self.save_scene_text(scene, Some(&expected_hash), &historical)
    }
    /// Restore one chapter/front/section content unit from a local Git commit
    /// through its optimistic write journal after snapshotting current state.
    pub fn restore_content_unit_from_git(
        &mut self,
        commit: &str,
        content_unit: ContentUnitId,
    ) -> Result<String> {
        let relative_path = self
            .store
            .content_unit_content_relative_path(content_unit)?;
        let relative_path = relative_path
            .to_str()
            .ok_or_else(|| AppError::Domain("content-unit path is not UTF-8".into()))?;
        let historical = story_git::GitHistory::open_existing(self.store.project_root())?
            .read_file_at(commit, relative_path)?;
        let historical = String::from_utf8(historical)
            .map_err(|_| AppError::Domain("historical content-unit text is not UTF-8".into()))?;
        let (current, expected_hash) = self.load_content_unit_text(content_unit)?;
        if current == historical {
            return Ok(expected_hash);
        }
        let title = self.get_content_unit(content_unit)?.title;
        self.git_snapshot(&format!(
            "Before restoring content unit {title} from {commit}"
        ))?;
        self.save_content_unit_text(content_unit, Some(&expected_hash), &historical)
    }
    pub fn git_history(&self, limit: usize) -> Result<Vec<story_git::GitCommit>> {
        Ok(story_git::GitHistory::open_existing(self.store.project_root())?.history(limit)?)
    }
    pub fn git_diff(&self, from: &str, to: &str, path: Option<&str>) -> Result<String> {
        Ok(
            story_git::GitHistory::open_existing(self.store.project_root())?
                .diff(from, to, path)?,
        )
    }
    pub fn git_search_history(
        &self,
        text: &str,
        path: Option<&str>,
        limit: usize,
    ) -> Result<Vec<story_git::HistoricalTextChange>> {
        Ok(
            story_git::GitHistory::open_existing(self.store.project_root())?
                .search_text_history(text, path, limit)?,
        )
    }
    pub fn git_blame(
        &self,
        path: &str,
        first_line: usize,
        last_line: usize,
    ) -> Result<Vec<story_git::BlamedLine>> {
        Ok(
            story_git::GitHistory::open_existing(self.store.project_root())?
                .blame(path, first_line, last_line)?,
        )
    }
    pub fn resolve_conflict(&mut self, txid: &str, resolution: ConflictResolution) -> Result<()> {
        Ok(self.store.resolve_write_conflict(txid, resolution)?)
    }
    pub fn resolve_content_unit_conflict(&mut self, txid: &str, use_prepared: bool) -> Result<()> {
        Ok(self
            .store
            .resolve_content_unit_conflict(txid, use_prepared)?)
    }
}

#[allow(dead_code)]
fn _storage_result(_: StorageResult<()>) {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn ranperen_character_mentions_match_multiple_whole_names_without_creating_combined_names() {
        let first = CharacterId::new();
        let second = CharacterId::new();
        let known = BTreeMap::from([
            (ranperen_entity_key("Ada Lovelace"), first),
            (ranperen_entity_key("Grace Hopper"), second),
        ]);
        assert_eq!(
            ranperen_character_mentions("Ada Lovelace Grace Hopper", &known),
            vec![first, second]
        );
        assert!(ranperen_character_mentions("Ada Lovelace-Smith", &known).is_empty());
    }

    #[test]
    fn ranperen_import_maps_synthetic_planning_rows_and_keeps_source_read_only() {
        use std::io::Write;
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("fixture.ods");
        let xml = r#"<document-content xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"><table:table table:name="Arc"><table:table-row><table:table-cell office:value-type="string"><text:p>Scene Description</text:p></table:table-cell><table:table-cell office:value-type="string"><text:p>Act</text:p></table:table-cell><table:table-cell office:value-type="string"><text:p>Chapter</text:p></table:table-cell><table:table-cell office:value-type="string"><text:p>Major</text:p></table:table-cell><table:table-cell office:value-type="string"><text:p>POV</text:p></table:table-cell><table:table-cell office:value-type="string"><text:p>Purpose</text:p></table:table-cell></table:table-row><table:table-row><table:table-cell office:value-type="string"><text:p>Crossing the bridge</text:p></table:table-cell><table:table-cell office:value-type="string"><text:p>Act One</text:p></table:table-cell><table:table-cell office:value-type="string"><text:p>Chapter One</text:p></table:table-cell><table:table-cell office:value-type="string"><text:p>Ada Lovelace; Grace Hopper; Mary Jackson</text:p></table:table-cell><table:table-cell office:value-type="string"><text:p>Ada Lovelace</text:p></table:table-cell><table:table-cell office:value-type="string"><text:p>Introduce the alliance</text:p></table:table-cell></table:table-row></table:table><table:table table:name="General"><table:table-row><table:table-cell office:value-type="string"><text:p>Full Name</text:p></table:table-cell><table:table-cell office:value-type="string"><text:p>Nickname</text:p></table:table-cell></table:table-row><table:table-row><table:table-cell office:value-type="string"><text:p>Ada Lovelace</text:p></table:table-cell><table:table-cell office:value-type="string"><text:p>Ada</text:p></table:table-cell></table:table-row><table:table-row><table:table-cell office:value-type="string"><text:p>Grace Hopper</text:p></table:table-cell><table:table-cell office:value-type="string"><text:p>Grace</text:p></table:table-cell></table:table-row></table:table><table:table table:name="Notes on Format"><table:table-row><table:table-cell office:value-type="string"><text:p>Keep the notes</text:p></table:table-cell></table:table-row></table:table></document-content>"#;
        let xml = xml.replace(
            "<table:table table:name=\"Arc\"><table:table-row>",
            "<table:table table:name=\"Arc\"><table:table-row><table:table-cell office:value-type=\"string\"><text:p>Timeline</text:p></table:table-cell></table:table-row><table:table-row>",
        );
        let xml = xml
            .replace(
                "<text:p>Purpose</text:p></table:table-cell></table:table-row><table:table-row>",
                "<text:p>Purpose</text:p></table:table-cell><table:table-cell office:value-type=\"string\"><text:p>Conflict / Conflict Type</text:p></table:table-cell></table:table-row><table:table-row>",
            )
            .replace(
                "<text:p>Introduce the alliance</text:p></table:table-cell></table:table-row>",
                "<text:p>Introduce the alliance</text:p></table:table-cell><table:table-cell office:value-type=\"string\"><text:p>External: river flood</text:p></table:table-cell></table:table-row>",
            );
        {
            let file = fs::File::create(&source).unwrap();
            let mut archive = zip::ZipWriter::new(file);
            let options = zip::write::FileOptions::default();
            archive.start_file("content.xml", options).unwrap();
            archive.write_all(xml.as_bytes()).unwrap();
            archive.finish().unwrap();
        }
        let original = fs::read(&source).unwrap();
        let workbook = story_import::inspect_ranperen_workbook(&source).unwrap();
        let project = root.path().join("project");
        let mut app = WriterApp::create_project(&project, "Synthetic planning import").unwrap();
        let result = app.import_ranperen_workbook(&workbook).unwrap();
        assert_eq!(result.status, "incomplete");
        assert!(result.warnings.iter().any(|warning| {
            warning.contains("Mary Jackson")
                && warning.contains("Major")
                && warning.contains("name-only dossier was created")
        }));
        assert_eq!(result.scenes.len(), 1);
        assert_eq!(result.characters, 3);
        assert_eq!(result.source_rows, 5);
        let source_reference = app
            .list_reading_documents()
            .unwrap()
            .into_iter()
            .find(|document| document.title.starts_with("Ranperen source workbook"))
            .unwrap();
        assert_eq!(source_reference.media_type, "text/plain");
        assert_eq!(
            source_reference.original_source_media_type.as_deref(),
            Some("application/vnd.oasis.opendocument.spreadsheet")
        );
        assert_eq!(
            fs::read(
                project.join(
                    source_reference
                        .original_source_relative_path
                        .as_ref()
                        .unwrap()
                )
            )
            .unwrap(),
            fs::read(&source).unwrap()
        );
        assert!(
            source_reference
                .extracted_text
                .contains("Column 1: Timeline")
        );
        let reopened_reference = app.get_reading_document(source_reference.id).unwrap();
        assert_eq!(
            fs::read(
                project.join(
                    reopened_reference
                        .original_source_relative_path
                        .as_ref()
                        .unwrap()
                )
            )
            .unwrap(),
            fs::read(&source).unwrap()
        );
        assert!(
            reopened_reference
                .extracted_text
                .contains("Column 1: Timeline")
        );
        let scene = app.get_scene_metadata(result.scenes[0]).unwrap();
        assert_eq!(scene.title, "Crossing the bridge");
        assert_eq!(scene.purpose, "Introduce the alliance");
        assert!(
            app.scene_custom_field_values(result.scenes[0])
                .unwrap()
                .iter()
                .any(|(definition, value)| {
                    definition.name == "Source Conflict Type"
                        && value
                            == &Some(story_core::FieldValue::Text("External: river flood".into()))
                })
        );
        assert_eq!(app.list_structural_nodes().unwrap().len(), 2);
        assert_eq!(fs::read(&source).unwrap(), original);
        app.validate_project().unwrap();
        drop(app);
        let restored = WriterApp::open_project(&project).unwrap();
        restored.validate_project().unwrap();
        assert_eq!(restored.list_scenes(false).unwrap().len(), 1);
        let imported_characters = restored.list_characters().unwrap();
        assert_eq!(imported_characters.len(), 3);
        let mary = imported_characters
            .iter()
            .find(|character| character.name == "Mary Jackson")
            .expect("scene-only character is retained as a name-only dossier");
        let mut actual = restored
            .scene_character_participation(result.scenes[0])
            .unwrap();
        actual.sort_by_key(|(id, _)| id.to_string());
        let mut expected = vec![
            (
                imported_characters[0].id,
                story_core::ParticipationRole::Pov,
            ),
            (
                imported_characters[1].id,
                story_core::ParticipationRole::Major,
            ),
            (mary.id, story_core::ParticipationRole::Major),
        ];
        expected.sort_by_key(|(id, _)| id.to_string());
        assert_eq!(actual, expected);
        assert_eq!(
            restored
                .get_scene_metadata(result.scenes[0])
                .unwrap()
                .purpose,
            "Introduce the alliance"
        );
        assert!(
            restored
                .scene_custom_field_values(result.scenes[0])
                .unwrap()
                .iter()
                .any(|(definition, value)| {
                    definition.name == "Source Conflict Type"
                        && value
                            == &Some(story_core::FieldValue::Text("External: river flood".into()))
                })
        );
    }

    #[test]
    fn scrivener_scene_status_respects_source_and_does_not_call_written_prose_an_idea() {
        let inventory = story_import::ScrivenerProjectInventory {
            source_path: "source.scriv".into(),
            source_fingerprint: "fingerprint".into(),
            title: "Book".into(),
            format_version: Some("2.0".into()),
            creator: None,
            project_metadata: std::collections::BTreeMap::new(),
            compile_settings: None,
            section_types: std::collections::BTreeMap::new(),
            level_types: std::collections::BTreeMap::new(),
            status_labels: std::collections::BTreeMap::from([("1".into(), "First Draft".into())]),
            items: Vec::new(),
            warnings: Vec::new(),
            unsupported: Vec::new(),
        };
        let item = |fields, synopsis, content| story_import::ScrivenerBinderItem {
            source_document_id: "source-scene".into(),
            parent_source_id: Some("chapter".into()),
            position: 0,
            title: "Imported scene".into(),
            type_code: None,
            area: "manuscript".into(),
            include_in_compile: Some(true),
            section_type_id: None,
            synopsis,
            notes_markdown: None,
            content_markdown: content,
            embedded_assets: Vec::new(),
            fields,
            unsupported: Vec::new(),
        };

        let written = item(
            std::collections::BTreeMap::new(),
            None,
            Some("A draft.".into()),
        );
        assert_eq!(
            scrivener_scene_status(&inventory, &written),
            SceneStatus::Imported
        );

        let explicitly_complete = item(
            std::collections::BTreeMap::from([("Status".into(), "Complete".into())]),
            None,
            Some("A draft.".into()),
        );
        assert_eq!(
            scrivener_scene_status(&inventory, &explicitly_complete),
            SceneStatus::Complete
        );

        let source_id_status = item(
            std::collections::BTreeMap::from([("Status".into(), "1".into())]),
            None,
            Some("A draft.".into()),
        );
        assert_eq!(
            scrivener_scene_status(&inventory, &source_id_status),
            SceneStatus::DraftComplete
        );

        let outlined = item(
            std::collections::BTreeMap::new(),
            Some("A beat".into()),
            None,
        );
        assert_eq!(
            scrivener_scene_status(&inventory, &outlined),
            SceneStatus::Outlined
        );

        let empty = item(std::collections::BTreeMap::new(), None, None);
        assert_eq!(
            scrivener_scene_status(&inventory, &empty),
            SceneStatus::Idea
        );
    }

    #[test]
    fn scrivener_project_metadata_populates_only_available_book_fields() {
        let dir = tempfile::tempdir().unwrap();
        let inventory = story_import::ScrivenerProjectInventory {
            source_path: "source.scriv".into(),
            source_fingerprint: "fingerprint".into(),
            title: "Source folder".into(),
            format_version: Some("2.0".into()),
            creator: None,
            project_metadata: std::collections::BTreeMap::from([
                ("ProjectTitle".into(), "Metadata title".into()),
                ("Author".into(), "Ada Example".into()),
                ("EbookLanguage".into(), "fr-CA".into()),
            ]),
            compile_settings: None,
            section_types: std::collections::BTreeMap::new(),
            level_types: std::collections::BTreeMap::new(),
            status_labels: std::collections::BTreeMap::new(),
            items: Vec::new(),
            warnings: Vec::new(),
            unsupported: Vec::new(),
        };
        assert_eq!(inventory.project_title(), Some("Metadata title"));
        let project = dir.path().join("Imported");
        let app = WriterApp::create_project_from_scrivener_inventory(
            &project,
            "Chosen title",
            BookType::Fiction,
            &inventory,
        )
        .unwrap();
        let metadata = app.get_project().unwrap();
        assert_eq!(metadata.title, "Chosen title");
        assert_eq!(metadata.author, "Ada Example");
        assert_eq!(metadata.language_code, "fr-CA");
        drop(app);
        let reopened = WriterApp::open_project(project).unwrap();
        assert_eq!(reopened.get_project().unwrap().author, "Ada Example");

        let inventory_without_author = story_import::ScrivenerProjectInventory {
            project_metadata: std::collections::BTreeMap::new(),
            ..inventory
        };
        let app = WriterApp::create_project_from_scrivener_inventory(
            dir.path().join("No Author"),
            "Untitled source",
            BookType::Fiction,
            &inventory_without_author,
        )
        .unwrap();
        assert!(app.get_project().unwrap().author.is_empty());
    }

    #[test]
    fn chronology_is_disabled_by_default_and_preferences_survive_reopen_and_relocation() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("Novel");
        let mut app = WriterApp::create_project(&project, "Novel").unwrap();
        assert_eq!(
            app.chronology_preferences().unwrap(),
            ChronologyPreferences::default()
        );
        let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
        let scene_id = app.create_scene(chapter, "Opening", 0).unwrap();
        assert!(!app.should_prompt_for_missing_scene_time(scene_id).unwrap());
        let scene_text = app.load_scene_text(scene_id).unwrap();
        let prompt_preferences = ChronologyPreferences {
            enabled: true,
            prompt_for_missing_scene_time: true,
            missing_scene_time_prompt_dismissed: false,
            calendar_origin: Some(StoryCalendarOrigin::new(1960, 7, 11, 9, 0).unwrap()),
            deadlines: vec![StoryDeadline {
                name: "Four-day deadline".into(),
                calendar_time: "1960-07-15 09:00".into(),
            }],
            active_deadline: Some("Four-day deadline".into()),
        };
        app.set_chronology_preferences(prompt_preferences.clone())
            .unwrap();
        assert!(app.should_prompt_for_missing_scene_time(scene_id).unwrap());
        app.update_scene_story_time(scene_id, StoryTime::exact(60), StoryTime::exact(120))
            .unwrap();
        assert!(!app.should_prompt_for_missing_scene_time(scene_id).unwrap());
        assert_eq!(app.load_scene_text(scene_id).unwrap(), scene_text);
        drop(app);

        let app = WriterApp::open_project(&project).unwrap();
        assert_eq!(app.chronology_preferences().unwrap(), prompt_preferences);
        let mut app = app;
        app.set_chronology_preferences(ChronologyPreferences {
            enabled: false,
            ..prompt_preferences.clone()
        })
        .unwrap();
        assert_eq!(
            app.chronology_preferences().unwrap().calendar_origin,
            prompt_preferences.calendar_origin
        );
        assert_eq!(
            app.chronology_preferences().unwrap().deadlines,
            prompt_preferences.deadlines
        );
        let archive = dir.path().join("chronology-backup.zip");
        app.backup_project_archive(&archive).unwrap();
        let restored = dir.path().join("Restored Novel");
        WriterApp::restore_project_archive(&archive, &restored).unwrap();
        let restored_app = WriterApp::open_project(&restored).unwrap();
        assert_eq!(
            restored_app.chronology_preferences().unwrap().deadlines,
            prompt_preferences.deadlines
        );
        assert_eq!(
            restored_app
                .chronology_preferences()
                .unwrap()
                .calendar_origin,
            prompt_preferences.calendar_origin
        );
        drop(app);

        let relocated = dir.path().join("Relocated Novel");
        fs::rename(&project, &relocated).unwrap();
        let reopened = WriterApp::open_project(&relocated).unwrap();
        assert_eq!(
            reopened.chronology_preferences().unwrap(),
            ChronologyPreferences {
                enabled: false,
                ..prompt_preferences
            }
        );
    }

    #[test]
    fn unicode_hygiene_policy_is_project_local_validated_and_survives_relocation() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("Novel");
        let mut app = WriterApp::create_project(&project, "Novel").unwrap();
        let mut policy = app.unicode_hygiene_policy().unwrap();
        assert_eq!(
            policy.default,
            story_core::unicode_hygiene::UnicodeInputPolicy::Normalise
        );
        policy.default = story_core::unicode_hygiene::UnicodeInputPolicy::Preserve;
        policy.language_overrides.insert(
            "en-GB".into(),
            story_core::unicode_hygiene::UnicodeInputPolicy::Review,
        );
        policy.language_overrides.insert(
            "fr".into(),
            story_core::unicode_hygiene::UnicodeInputPolicy::Normalise,
        );
        app.set_unicode_hygiene_policy(&policy).unwrap();
        drop(app);

        let relocated = dir.path().join("Relocated Novel");
        fs::rename(&project, &relocated).unwrap();
        let mut reopened = WriterApp::open_project(&relocated).unwrap();
        assert_eq!(reopened.unicode_hygiene_policy().unwrap(), policy);

        let mut invalid = policy.clone();
        invalid.language_overrides.insert(
            "en--GB".into(),
            story_core::unicode_hygiene::UnicodeInputPolicy::Review,
        );
        assert!(reopened.set_unicode_hygiene_policy(&invalid).is_err());
        assert_eq!(reopened.unicode_hygiene_policy().unwrap(), policy);
        assert!(invalid.validate().is_err());
    }

    #[test]
    fn emacs_tags_export_points_to_stable_symbol_index_entries_and_keeps_utf8_offsets() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(dir.path().join("Novel"), "Novel").unwrap();
        let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
        let scene = app.create_scene(chapter, "Mára arrives", 0).unwrap();
        let character = app.create_character("Mára Venn").unwrap();
        app.add_character_alias(character, "Mára").unwrap();

        let definitions = app.list_project_symbols().unwrap();
        assert!(definitions.iter().any(|symbol| {
            symbol.entity_kind == "scene"
                && symbol.entity_id == scene.to_string()
                && symbol
                    .source_path
                    .as_ref()
                    .is_some_and(|path| path.starts_with("manuscript"))
        }));
        let export = app.build_emacs_tags_export().unwrap();
        assert!(
            export
                .symbols_markdown
                .contains("## character: Mára Venn [")
        );
        assert!(export.symbols_markdown.contains("## scene: Mára arrives ["));
        assert!(export.tags_file.starts_with("\u{c}\nsymbols.md,"));
        assert!(export.tags_file.contains("\u{7f}Mára\u{1}"));
        assert!(export.tags_file.contains("\u{7f}Mára Venn\u{1}"));

        let record = export
            .tags_file
            .split('\n')
            .find(|line| line.contains("\u{7f}Mára\u{1}"))
            .unwrap();
        let (_, coordinates) = record.split_once('\u{1}').unwrap();
        let (line, offset) = coordinates.split_once(',').unwrap();
        let line: usize = line.parse().unwrap();
        let offset: usize = offset.parse().unwrap();
        assert!(line > 1);
        assert!(export.symbols_markdown.is_char_boundary(offset));
        assert!(export.symbols_markdown[offset..].starts_with("## character: Mára Venn ["));

        let path = app.export_emacs_tags().unwrap();
        assert!(path.ends_with(".writers-ide/tags/TAGS"));
        assert_eq!(fs::read_to_string(path).unwrap(), export.tags_file);
    }

    #[test]
    fn declarative_nonfiction_template_creates_direct_prose_and_round_trips() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("Reference Book");
        let template = BuiltinTemplate::NonfictionBook.definition();
        let mut app =
            WriterApp::create_project_from_definition(&path, "Reference Book", &template).unwrap();
        let project = app.get_project().unwrap();
        assert_eq!(project.book_type, BookType::Nonfiction);
        assert_eq!(project.template_id.as_deref(), Some("nonfiction-book"));
        let chapters = app.list_structural_nodes().unwrap();
        assert_eq!(chapters.len(), 1);
        let bodies = app.list_content_units(false).unwrap();
        assert_eq!(bodies.len(), 1);
        let body = bodies[0].id;
        let (_, hash) = app.load_content_unit_text(body).unwrap();
        app.save_content_unit_text(body, Some(&hash), "Direct chapter prose.")
            .unwrap();
        drop(app);
        let reopened = WriterApp::open_project(&path).unwrap();
        assert_eq!(
            reopened.load_content_unit_text(body).unwrap().0,
            "Direct chapter prose."
        );
        assert!(reopened.list_scenes(false).unwrap().is_empty());
        let compiled = reopened
            .compile_artifact(story_document::CompileFormat::Markdown, false)
            .unwrap();
        let compiled = String::from_utf8(compiled.bytes).unwrap();
        assert!(compiled.contains("Direct chapter prose."));
    }

    #[test]
    fn template_with_required_field_without_default_does_not_publish_a_project() {
        let root = tempfile::tempdir().unwrap();
        let destination = root.path().join("Book");
        let mut template = BuiltinTemplate::NonfictionBook.definition();
        template
            .custom_fields
            .push(story_core::ProjectTemplateCustomField {
                key: "review".into(),
                name: "Review".into(),
                field_type: FieldType::Text,
                required: true,
                default_value: None,
                enum_values: vec![],
                reference_kind: None,
            });

        assert!(
            WriterApp::create_project_from_definition(&destination, "Book", &template).is_err()
        );
        assert!(!destination.exists());
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 0);
    }

    #[test]
    fn saving_project_as_template_preserves_structure_but_never_copies_prose() {
        let directory = tempfile::tempdir().unwrap();
        let source_path = directory.path().join("Source");
        let mut source = WriterApp::create_project_with_type(
            &source_path,
            "Private Source Book",
            BookType::Nonfiction,
        )
        .unwrap();
        let part = source.create_section("Part One", 0).unwrap();
        let subsection = source.create_section("Background", 1).unwrap();
        source
            .move_structural_node(subsection, Some(part), 0)
            .unwrap();
        let chapter = source
            .create_chapter(Some(subsection), "Chapter One", 0)
            .unwrap();
        let chapter_section = source
            .create_structural_node(
                Some(chapter),
                story_core::NodeKind::Section,
                "Nested section",
                0,
            )
            .unwrap();
        let scene = source
            .create_scene(chapter_section, "Section scene", 0)
            .unwrap();
        let (_, scene_hash) = source.load_scene_text(scene).unwrap();
        source
            .save_scene_text(scene, Some(&scene_hash), "PRIVATE SCENE TEXT")
            .unwrap();
        let section_body = source
            .create_content_unit(
                ContentUnitKind::SectionBody,
                "Section introduction",
                Some(subsection),
                0,
                Some(450),
            )
            .unwrap();
        let (_, section_hash) = source.load_content_unit_text(section_body).unwrap();
        source
            .save_content_unit_text(
                section_body,
                Some(&section_hash),
                "UNIQUE PRIVATE SECTION PROSE",
            )
            .unwrap();
        let chapter_body = source
            .create_content_unit(
                ContentUnitKind::ChapterBody,
                "Chapter One prose",
                Some(chapter),
                0,
                Some(1200),
            )
            .unwrap();
        let (_, chapter_hash) = source.load_content_unit_text(chapter_body).unwrap();
        source
            .save_content_unit_text(
                chapter_body,
                Some(&chapter_hash),
                "UNIQUE PRIVATE CHAPTER PROSE",
            )
            .unwrap();
        source
            .create_content_unit(ContentUnitKind::FrontMatter, "Dedication", None, 0, None)
            .unwrap();
        source
            .define_custom_field(&CustomFieldDefinition {
                id: FieldId::new(),
                name: "Review state".into(),
                field_type: FieldType::Enum,
                required: false,
                default_value: Some(FieldValue::Enum("draft".into())),
                enum_values: vec!["draft".into(), "review".into()],
                reference_kind: None,
            })
            .unwrap();

        let template = source
            .project_template_from_current("field-guide", "Field Guide")
            .unwrap();
        let encoded = toml::to_string_pretty(&template).unwrap();
        assert!(!encoded.contains("UNIQUE PRIVATE"));
        assert!(!encoded.contains("PRIVATE SCENE TEXT"));
        assert!(!encoded.contains("Private Source Book"));
        assert_eq!(
            toml::from_str::<ProjectTemplate>(&encoded).unwrap(),
            template
        );
        assert_eq!(template.book_type, BookType::Nonfiction);
        assert_eq!(template.nodes.len(), 4);
        assert_eq!(template.content_units.len(), 3);
        assert_eq!(template.custom_fields.len(), 1);
        assert_eq!(template.custom_fields[0].name, "Review state");
        assert_eq!(
            template.custom_fields[0].default_value,
            Some(FieldValue::Enum("draft".into()))
        );
        assert_eq!(template.scenes.len(), 1);
        let nested_section_key = template
            .nodes
            .iter()
            .find(|node| node.title == "Nested section")
            .unwrap()
            .key
            .clone();
        assert_eq!(template.scenes[0].chapter_key, nested_section_key);
        assert!(template.nodes.iter().any(|node| node.parent_key.is_some()));

        let restored_path = directory.path().join("FromTemplate");
        let restored =
            WriterApp::create_project_from_definition(&restored_path, "New Field Guide", &template)
                .unwrap();
        assert_eq!(restored.list_scenes(false).unwrap().len(), 1);
        assert_eq!(restored.list_structural_nodes().unwrap().len(), 4);
        let restored_parent = restored
            .list_structural_nodes()
            .unwrap()
            .into_iter()
            .find(|node| node.title == "Nested section")
            .unwrap();
        let restored_scene = restored.list_scenes(false).unwrap();
        assert_eq!(restored_scene.len(), 1);
        assert_eq!(restored_scene[0].chapter_id, Some(restored_parent.id));
        assert!(
            restored
                .load_scene_text(restored_scene[0].scene.id)
                .unwrap()
                .0
                .is_empty()
        );
        let restored_units = restored.list_content_units(false).unwrap();
        assert_eq!(restored_units.len(), 3);
        let restored_fields = restored.list_custom_field_definitions().unwrap();
        assert_eq!(restored_fields.len(), 1);
        assert_eq!(restored_fields[0].name, "Review state");
        for unit in restored_units {
            assert!(
                restored
                    .load_content_unit_text(unit.id)
                    .unwrap()
                    .0
                    .is_empty()
            );
        }
    }

    #[test]
    fn custom_template_deserialization_rejects_unmapped_keys() {
        let source = r#"
schema_version = 1
template_revision = 1
id = "custom"
name = "Custom"
book_type = "nonfiction"
unexpected_prose = "must not be silently discarded"
"#;
        assert!(toml::from_str::<ProjectTemplate>(source).is_err());
    }

    #[test]
    fn user_writing_language_is_independent_and_seeds_new_projects() {
        let dir = tempfile::tempdir().unwrap();
        let preferences_path = dir.path().join("config/preferences.toml");
        let preferences = UserPreferences {
            ui_language: "en-GB".into(),
            default_writing_language: "it-IT".into(),
        };
        write_user_preferences_at(&preferences_path, &preferences).unwrap();
        assert_eq!(
            read_user_preferences_at(&preferences_path).unwrap(),
            preferences
        );
        let app = WriterApp::create_project_with_preferences(
            dir.path().join("Novel"),
            "Novel",
            &preferences,
        )
        .unwrap();
        assert_eq!(app.get_project().unwrap().language_code, "it-IT");
        assert_eq!(preferences.ui_language, "en-GB");
    }

    #[test]
    fn continuous_manuscript_source_order_includes_excluded_prose_and_omits_unplaced_scenes() {
        let directory = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(directory.path().join("Guide"), "Guide").unwrap();
        let section = app.create_section("Part One", 0).unwrap();
        let section_body = app
            .create_content_unit(
                ContentUnitKind::SectionBody,
                "Part One prose",
                Some(section),
                0,
                None,
            )
            .unwrap();
        let first_chapter = app.create_chapter(Some(section), "Chapter One", 0).unwrap();
        let chapter_body = app
            .create_content_unit(
                ContentUnitKind::ChapterBody,
                "Chapter One opening prose",
                Some(first_chapter),
                0,
                None,
            )
            .unwrap();
        let first_scene = app.create_scene(first_chapter, "First scene", 0).unwrap();
        let excluded_scene = app
            .create_scene(first_chapter, "Excluded scene", 1)
            .unwrap();
        app.set_scene_included(excluded_scene, false).unwrap();
        let second_chapter = app.create_chapter(Some(section), "Chapter Two", 1).unwrap();
        let later_scene = app.create_scene(second_chapter, "Later scene", 0).unwrap();
        let _unplaced = app
            .create_unplaced_scene("Unplaced research draft")
            .unwrap();

        let sources = app.list_manuscript_documents(Some(section)).unwrap();
        assert_eq!(
            sources,
            vec![
                ManuscriptDocumentReference {
                    identity: ManuscriptDocumentIdentity::ContentUnit(section_body),
                    title: "Part One prose".into(),
                },
                ManuscriptDocumentReference {
                    identity: ManuscriptDocumentIdentity::ContentUnit(chapter_body),
                    title: "Chapter One opening prose".into(),
                },
                ManuscriptDocumentReference {
                    identity: ManuscriptDocumentIdentity::Scene(first_scene),
                    title: "First scene".into(),
                },
                ManuscriptDocumentReference {
                    identity: ManuscriptDocumentIdentity::Scene(excluded_scene),
                    title: "Excluded scene".into(),
                },
                ManuscriptDocumentReference {
                    identity: ManuscriptDocumentIdentity::Scene(later_scene),
                    title: "Later scene".into(),
                },
            ],
            "the edit projection uses structural order, retains excluded author material, and does not claim unplaced prose"
        );
        assert_eq!(
            app.list_manuscript_documents(None).unwrap(),
            sources,
            "the whole-book projection includes a root section exactly once"
        );
        assert!(app.list_manuscript_documents(Some(NodeId::new())).is_err());
    }

    #[test]
    fn continuous_manuscript_order_recurses_through_scene_and_mixed_structural_parents() {
        let directory = tempfile::tempdir().unwrap();
        let project = directory.path().join("Nested");
        let mut app = WriterApp::create_project(&project, "Nested").unwrap();
        let root_scene = app.store.create_book_scene(0, "Root scene").unwrap();
        let child_scene = app
            .store
            .create_scene_under_scene(root_scene, 0, "Scene child")
            .unwrap();
        let section = app
            .store
            .create_node_under_scene(root_scene, NodeKind::Section, "Nested section", 1)
            .unwrap();
        let section_body = app
            .create_content_unit(
                ContentUnitKind::SectionBody,
                "Section prose",
                Some(section),
                0,
                None,
            )
            .unwrap();
        let chapter = app
            .create_chapter(Some(section), "Nested chapter", 0)
            .unwrap();
        let chapter_body = app
            .create_content_unit(
                ContentUnitKind::ChapterBody,
                "Chapter prose",
                Some(chapter),
                0,
                None,
            )
            .unwrap();
        for (document, text) in [
            (section_body, "Section prose"),
            (chapter_body, "Chapter prose"),
        ] {
            let (_, hash) = app.store.load_content_unit_text(document).unwrap();
            app.store
                .save_content_unit_text(document, Some(&hash), text)
                .unwrap();
        }
        let chapter_scene = app.create_scene(chapter, "Chapter scene", 0).unwrap();
        for (scene, text) in [
            (root_scene, "Root scene prose"),
            (child_scene, "Child scene prose"),
            (chapter_scene, "Chapter scene prose"),
        ] {
            let (_, hash) = app.store.load_text(scene).unwrap();
            app.store.save_text(scene, Some(&hash), text).unwrap();
        }

        let expected = vec![
            ManuscriptDocumentReference {
                identity: ManuscriptDocumentIdentity::Scene(root_scene),
                title: "Root scene".into(),
            },
            ManuscriptDocumentReference {
                identity: ManuscriptDocumentIdentity::Scene(child_scene),
                title: "Scene child".into(),
            },
            ManuscriptDocumentReference {
                identity: ManuscriptDocumentIdentity::ContentUnit(section_body),
                title: "Section prose".into(),
            },
            ManuscriptDocumentReference {
                identity: ManuscriptDocumentIdentity::ContentUnit(chapter_body),
                title: "Chapter prose".into(),
            },
            ManuscriptDocumentReference {
                identity: ManuscriptDocumentIdentity::Scene(chapter_scene),
                title: "Chapter scene".into(),
            },
        ];
        assert_eq!(app.list_manuscript_documents(None).unwrap(), expected);
        assert_eq!(
            app.list_manuscript_documents(Some(section)).unwrap(),
            expected[2..]
        );
        drop(app);

        let reopened = WriterApp::open_project(&project).unwrap();
        assert_eq!(reopened.list_manuscript_documents(None).unwrap(), expected);
        let compile_input = reopened.processing_input().unwrap();
        assert_eq!(
            compile_input
                .scenes
                .iter()
                .find(|scene| scene.id == child_scene.to_string())
                .unwrap()
                .parent_scene_id,
            Some(root_scene.to_string()),
            "the pipeline snapshot retains Scene parent identity"
        );
        assert_eq!(
            compile_input
                .groups
                .iter()
                .find(|node| node.id == section.to_string())
                .unwrap()
                .parent_scene_id,
            Some(root_scene.to_string()),
            "the pipeline snapshot retains structural children of a Scene"
        );
        let (compiled, _) = story_pipeline::compile_ir(&compile_input).render_markdown();
        let ordered_prose = [
            "Root scene prose",
            "Child scene prose",
            "Section prose",
            "Chapter prose",
            "Chapter scene prose",
        ];
        let mut offset = 0;
        for text in ordered_prose {
            let found = compiled[offset..]
                .find(text)
                .unwrap_or_else(|| panic!("missing or misordered `{text}` in:\n{compiled}"));
            offset += found + text.len();
        }
    }

    #[test]
    fn invalid_user_language_preferences_are_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("preferences.toml");
        fs::write(
            &path,
            "ui_language = 'en'\ndefault_writing_language = 'not a tag'\n",
        )
        .unwrap();
        assert!(read_user_preferences_at(&path).is_err());
    }

    #[test]
    fn event_dependency_review_uses_uncertain_story_intervals() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(dir.path().join("Events"), "Events").unwrap();
        let first = EventId::new();
        let second = EventId::new();
        app.add_story_event(&StoryEvent {
            id: first,
            title: "Message sent".into(),
            description: String::new(),
            start: StoryTime::exact(10),
            end: StoryTime::exact(12),
            source_time_text: "day 1".into(),
        })
        .unwrap();
        let mut second_event = StoryEvent {
            id: second,
            title: "Reply received".into(),
            description: String::new(),
            start: StoryTime::new(Some(20), Some(15), Some(25), TimePrecision::Bounded).unwrap(),
            end: StoryTime::unknown(),
            source_time_text: "sometime later".into(),
        };
        app.add_story_event(&second_event).unwrap();
        app.add_event_dependency(&StoryEventDependency {
            predecessor: first,
            successor: second,
            kind: "precedes".into(),
            notes: "Communication order".into(),
        })
        .unwrap();
        let findings = app.inspect_event_dependencies().unwrap();
        assert_eq!(findings[0].1.status, story_analysis::InspectionStatus::Pass);
        second_event.start =
            StoryTime::new(Some(12), Some(11), Some(13), TimePrecision::Bounded).unwrap();
        app.update_story_event(&second_event).unwrap();
        assert_eq!(
            app.inspect_event_dependencies().unwrap()[0].1.status,
            story_analysis::InspectionStatus::Unknown
        );
    }
    #[test]
    fn suggestion_replacement_is_journalled_unicode_safe_and_rejects_stale_sources() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(dir.path().join("Novel"), "Novel").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let scene = app.create_scene(chapter, "Scene", 0).unwrap();
        let (_, initial_hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&initial_hash), "Mara said teh word.")
            .unwrap();
        let (source, analyzed_hash) = app.load_scene_text(scene).unwrap();
        let start = source.find("teh").unwrap();
        let replacement_hash = app
            .apply_scene_text_suggestion(
                scene,
                &analyzed_hash,
                start..start + "teh".len(),
                "teh",
                "the",
            )
            .unwrap();
        assert_eq!(app.load_scene_text(scene).unwrap().0, "Mara said the word.");

        assert!(matches!(
            app.apply_scene_text_suggestion(scene, &analyzed_hash, start..start + 3, "teh", "the",),
            Err(AppError::Storage(StorageError::Conflict(_)))
        ));
        assert!(matches!(
            app.apply_scene_text_suggestion(
                scene,
                &replacement_hash,
                start..start + 3,
                "teh",
                "the",
            ),
            Err(AppError::Storage(StorageError::Conflict(_)))
        ));
        assert!(matches!(
            app.apply_scene_text_suggestion(
                scene,
                &replacement_hash,
                1..2,
                "not the selected passage",
                "á",
            ),
            Err(AppError::Storage(StorageError::Conflict(_)))
        ));
        assert_eq!(app.load_scene_text(scene).unwrap().0, "Mara said the word.");
    }
    #[test]
    fn content_unit_suggestion_is_revision_checked_and_persisted() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(dir.path().join("Novel"), "Novel").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let unit = app
            .create_content_unit(
                ContentUnitKind::ChapterBody,
                "Chapter prose",
                Some(chapter),
                0,
                None,
            )
            .unwrap();
        let (_, initial_hash) = app.load_content_unit_text(unit).unwrap();
        app.save_content_unit_text(unit, Some(&initial_hash), "They is ready.")
            .unwrap();
        let (source, analyzed_hash) = app.load_content_unit_text(unit).unwrap();
        let start = source.find("is").unwrap();
        app.apply_content_unit_text_suggestion(unit, &analyzed_hash, start..start + 2, "is", "are")
            .unwrap();
        assert_eq!(
            app.load_content_unit_text(unit).unwrap().0,
            "They are ready."
        );
        assert!(matches!(
            app.apply_content_unit_text_suggestion(
                unit,
                &analyzed_hash,
                start..start + 2,
                "is",
                "are",
            ),
            Err(AppError::Storage(StorageError::Conflict(_)))
        ));
    }
    #[test]
    fn suggestion_replacement_preserves_grapheme_bytes_and_persists_after_reopen() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("Novel");
        let mut app = WriterApp::create_project(&project, "Novel").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let scene = app.create_scene(chapter, "Scene", 0).unwrap();
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), "Élodie has teh map.")
            .unwrap();
        let (source, analyzed_hash) = app.load_scene_text(scene).unwrap();
        let start = source.find("teh").unwrap();
        let updated_hash = app
            .apply_scene_text_suggestion(scene, &analyzed_hash, start..start + 3, "teh", "the")
            .unwrap();
        assert!(matches!(
            app.apply_scene_text_suggestion(scene, &updated_hash, 1..2, "", "x"),
            Err(AppError::Domain(_))
        ));
        drop(app);
        let reopened = WriterApp::open_project(&project).unwrap();
        assert_eq!(
            reopened.load_scene_text(scene).unwrap().0,
            "Élodie has the map."
        );
    }
    #[test]
    fn application_vertical_slice_survives_reopen_and_relocation() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("Novel");
        let mut app = WriterApp::create_project(&p, "Novel").unwrap();
        let first = app.create_chapter(None, "First", 0).unwrap();
        let second = app.create_chapter(None, "Second", 1).unwrap();
        let scene = app.create_scene(first, "Arrival", 0).unwrap();
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), "The gate opened. Mara stepped through.")
            .unwrap();
        let mut row = app.get_scene(scene).unwrap().scene;
        row.synopsis = "Arrival and choice".into();
        row.status = SceneStatus::DraftComplete;
        row.target_words = Some(14);
        app.update_scene_metadata(&row).unwrap();
        app.move_scene(scene, second, 0).unwrap();
        drop(app);
        let moved = d.path().join("Relocated");
        fs::rename(&p, &moved).unwrap();
        let app = WriterApp::open_project(&moved).unwrap();
        app.validate_project().unwrap();
        let got = app.get_scene(scene).unwrap();
        assert_eq!(got.chapter_id, Some(second));
        assert_eq!(got.scene.synopsis, "Arrival and choice");
        assert_eq!(got.scene.status, SceneStatus::DraftComplete);
        assert_eq!(
            app.load_scene_text(scene).unwrap().0,
            "The gate opened. Mara stepped through."
        );
        let pipeline = app.processing_input().unwrap();
        assert_eq!(pipeline.scenes[0].id, scene.to_string());
        assert_eq!(
            pipeline.scenes[0].text,
            "The gate opened. Mara stepped through."
        );
        assert!(
            app.run_processing()
                .unwrap()
                .iter()
                .all(|stage| stage.status == story_pipeline::StageStatus::Complete)
        );
        assert!(
            app.run_processing()
                .unwrap()
                .iter()
                .all(|stage| stage.status == story_pipeline::StageStatus::Cached)
        );
    }

    #[test]
    fn nonfiction_chapter_prose_is_a_content_unit_not_a_scene() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("Field Guide");
        let mut app = WriterApp::create_project_from_template(
            &path,
            "Field Guide",
            BuiltinTemplate::BlankNonfiction,
        )
        .unwrap();
        let chapter = app.create_chapter(None, "Introduction", 0).unwrap();
        let body = app
            .create_content_unit(
                ContentUnitKind::ChapterBody,
                "Introduction",
                Some(chapter),
                0,
                None,
            )
            .unwrap();
        let (_, hash) = app.load_content_unit_text(body).unwrap();
        app.save_content_unit_text(body, Some(&hash), "This is direct chapter prose.")
            .unwrap();
        assert!(app.list_scenes(false).unwrap().is_empty());
        assert_eq!(
            app.get_project().unwrap().template_id.as_deref(),
            Some("blank-nonfiction")
        );
        let input = app.processing_input().unwrap();
        assert!(input.scenes.is_empty());
        assert_eq!(input.content_units.len(), 1);
        assert!(input.content_units[0].text.contains("direct chapter prose"));
        let (compiled, _) = story_pipeline::compile_ir(&input).render_markdown();
        assert_eq!(
            compiled,
            "---\nlang: en-GB\n---\n\n## Introduction\n\nThis is direct chapter prose.\n\n"
        );
    }

    #[test]
    fn git_snapshots_pair_manuscript_and_metadata_and_skip_unchanged_projects() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("Novel");
        let mut app = WriterApp::create_project(&project, "Novel").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let scene = app.create_scene(chapter, "Opening", 0).unwrap();
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), "First draft.")
            .unwrap();
        let first = app.git_snapshot("First draft").unwrap().unwrap();
        assert!(app.git_snapshot("No changes").unwrap().is_none());
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), "Revised draft.")
            .unwrap();
        let second = app.git_snapshot("Revision").unwrap().unwrap();
        assert_ne!(first, second);
        assert_eq!(app.git_history(10).unwrap().len(), 2);
        assert!(
            app.git_diff(&first, &second, Some(&format!("manuscript/{scene}.md")))
                .unwrap()
                .contains("Revised draft")
        );
        assert!(project.join("snapshots/database.sql").exists());
        assert!(app.git_diff(&first, &second, Some("story.db")).is_err());
    }

    #[test]
    fn git_remote_backup_and_fast_forward_retrieval_reconcile_manuscript_and_metadata() {
        use std::process::Command;

        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("Novel");
        let bare = dir.path().join("backup.git");
        let remote_work = dir.path().join("RemoteWork");
        let mut app = WriterApp::create_project(&project, "Novel").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let scene = app.create_scene(chapter, "Opening", 0).unwrap();
        let (_, expected) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&expected), "Local draft.")
            .unwrap();
        app.git_snapshot("Initial shared version").unwrap();
        let branch = story_git::GitHistory::open_existing(&project)
            .unwrap()
            .current_branch()
            .unwrap();
        assert!(
            Command::new("git")
                .args(["init", "--bare", bare.to_str().unwrap()])
                .output()
                .unwrap()
                .status
                .success()
        );
        app.add_git_remote("backup", bare.to_str().unwrap())
            .unwrap();
        app.back_up_git_branch("backup", &branch).unwrap();
        drop(app);

        let cloned = Command::new("git")
            .args([
                "clone",
                "--quiet",
                "--branch",
                &branch,
                bare.to_str().unwrap(),
                remote_work.to_str().unwrap(),
            ])
            .output()
            .unwrap();
        assert!(
            cloned.status.success(),
            "{}",
            String::from_utf8_lossy(&cloned.stderr)
        );
        ProjectStore::restore_metadata_snapshot(&remote_work).unwrap();
        let mut remote_app = WriterApp::open_project(&remote_work).unwrap();
        let (_, expected) = remote_app.load_scene_text(scene).unwrap();
        remote_app
            .save_scene_text(scene, Some(&expected), "Remote revision.")
            .unwrap();
        remote_app.back_up_git_branch("origin", &branch).unwrap();
        drop(remote_app);

        let mut local_app = WriterApp::open_project(&project).unwrap();
        let retrieved = local_app.retrieve_git_branch("backup", &branch).unwrap();
        assert_eq!(
            local_app.load_scene_text(scene).unwrap().0,
            "Remote revision."
        );
        assert_eq!(local_app.git_history(1).unwrap()[0].id, retrieved);
        assert_eq!(local_app.get_scene(scene).unwrap().scene.title, "Opening");
        local_app.validate_project().unwrap();
    }

    #[test]
    fn git_remote_retrieval_reports_divergence_without_replacing_local_content() {
        use std::process::Command;

        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("Novel");
        let bare = dir.path().join("backup.git");
        let remote_work = dir.path().join("RemoteWork");
        let mut local = WriterApp::create_project(&project, "Novel").unwrap();
        let chapter = local.create_chapter(None, "Chapter", 0).unwrap();
        let scene = local.create_scene(chapter, "Opening", 0).unwrap();
        let (_, expected) = local.load_scene_text(scene).unwrap();
        local
            .save_scene_text(scene, Some(&expected), "Shared base.")
            .unwrap();
        local.git_snapshot("Shared base").unwrap();
        let branch = story_git::GitHistory::open_existing(&project)
            .unwrap()
            .current_branch()
            .unwrap();
        assert!(
            Command::new("git")
                .args(["init", "--bare", bare.to_str().unwrap()])
                .output()
                .unwrap()
                .status
                .success()
        );
        local
            .add_git_remote("backup", bare.to_str().unwrap())
            .unwrap();
        local.back_up_git_branch("backup", &branch).unwrap();

        let cloned = Command::new("git")
            .args([
                "clone",
                "--quiet",
                "--branch",
                &branch,
                bare.to_str().unwrap(),
                remote_work.to_str().unwrap(),
            ])
            .output()
            .unwrap();
        assert!(
            cloned.status.success(),
            "{}",
            String::from_utf8_lossy(&cloned.stderr)
        );
        ProjectStore::restore_metadata_snapshot(&remote_work).unwrap();
        let mut remote = WriterApp::open_project(&remote_work).unwrap();
        let (_, expected) = remote.load_scene_text(scene).unwrap();
        remote
            .save_scene_text(scene, Some(&expected), "Remote branch.")
            .unwrap();
        remote.back_up_git_branch("origin", &branch).unwrap();
        drop(remote);

        let (_, expected) = local.load_scene_text(scene).unwrap();
        local
            .save_scene_text(scene, Some(&expected), "Local branch.")
            .unwrap();
        local.git_snapshot("Local branch").unwrap();
        let error = local.retrieve_git_branch("backup", &branch).unwrap_err();
        assert!(error.to_string().contains("diverges from local history"));
        assert_eq!(local.load_scene_text(scene).unwrap().0, "Local branch.");
        local.validate_project().unwrap();
    }

    #[test]
    fn automatic_git_snapshots_run_only_when_due_and_skip_unchanged_projects() {
        let root = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
        app.set_git_auto_snapshot_interval(Some(1)).unwrap();
        assert!(app.git_auto_snapshot_if_due(1_000).unwrap().is_some());
        assert!(app.git_auto_snapshot_if_due(1_059).unwrap().is_none());
        assert!(app.git_auto_snapshot_if_due(1_060).unwrap().is_none());
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let scene = app.create_scene(chapter, "Scene", 0).unwrap();
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), "Changed prose.")
            .unwrap();
        assert!(app.git_auto_snapshot_if_due(1_119).unwrap().is_none());
        assert!(app.git_auto_snapshot_if_due(1_120).unwrap().is_some());
        app.set_git_auto_snapshot_interval(None).unwrap();
        assert!(app.git_auto_snapshot_if_due(10_000).unwrap().is_none());
    }

    #[test]
    fn exit_snapshots_are_opt_in_and_interval_changes_preserve_the_setting() {
        let root = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
        assert!(app.git_auto_snapshot_on_exit().unwrap().is_none());
        app.set_git_snapshot_on_exit(true).unwrap();
        assert!(app.git_auto_snapshot_on_exit().unwrap().is_some());
        assert!(app.git_auto_snapshot_on_exit().unwrap().is_none());
        app.set_git_auto_snapshot_interval(Some(30)).unwrap();
        assert!(app.git_auto_snapshot_on_exit().unwrap().is_none());
        app.set_git_snapshot_on_exit(false).unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        app.create_scene(chapter, "Scene", 0).unwrap();
        assert!(app.git_auto_snapshot_on_exit().unwrap().is_none());
    }

    #[test]
    fn git_restores_one_scene_through_journal_and_snapshots_current_prose() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("Novel");
        let mut app = WriterApp::create_project(&project, "Novel").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let scene = app.create_scene(chapter, "Opening", 0).unwrap();
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), "Original version.")
            .unwrap();
        let original = app.git_snapshot("Original prose").unwrap().unwrap();
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), "Current revision.")
            .unwrap();

        app.restore_scene_from_git(&original, scene).unwrap();
        assert_eq!(app.load_scene_text(scene).unwrap().0, "Original version.");
        let history = app.git_history(10).unwrap();
        assert_eq!(history.len(), 2);
        assert!(
            history[0]
                .subject
                .contains("Before restoring scene Opening")
        );
        assert!(
            app.git_diff(
                &history[1].id,
                &history[0].id,
                Some(&format!("manuscript/{scene}.md"))
            )
            .unwrap()
            .contains("Current revision.")
        );
        assert!(app.restore_scene_from_git("not-a-commit", scene).is_err());
    }

    #[test]
    fn git_recovers_archived_scene_as_new_identity_with_core_metadata() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(dir.path().join("Novel"), "Novel").unwrap();
        let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
        let original = app.create_scene(chapter, "Lost scene", 0).unwrap();
        let mut metadata = app.get_scene(original).unwrap().scene;
        metadata.synopsis = "An important turn".into();
        metadata.purpose = "Reveal the map".into();
        metadata.goal = "Find the route".into();
        metadata.outcome = "The route is found".into();
        app.update_scene_metadata(&metadata).unwrap();
        let (_, expected) = app.load_scene_text(original).unwrap();
        app.save_scene_text(original, Some(&expected), "The map opened.")
            .unwrap();
        let commit = app
            .git_snapshot("Before accidental deletion")
            .unwrap()
            .unwrap();
        app.archive_scene(original).unwrap();

        let restored = app
            .restore_deleted_scene_as_new(&commit, original, chapter, 0)
            .unwrap();
        assert_ne!(restored, original);
        let restored_record = app.get_scene(restored).unwrap();
        assert_eq!(restored_record.scene.title, "Lost scene");
        assert_eq!(restored_record.scene.synopsis, "An important turn");
        assert_eq!(restored_record.scene.purpose, "Reveal the map");
        assert_eq!(restored_record.chapter_id, Some(chapter));
        assert_eq!(app.load_scene_text(restored).unwrap().0, "The map opened.");
        assert!(
            app.list_scenes(false)
                .unwrap()
                .iter()
                .any(|item| item.scene.id == restored)
        );
    }

    #[test]
    fn custom_field_rename_preserves_values_and_rejects_invalid_names() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("Novel");
        let mut app = WriterApp::create_project(&project, "Novel").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let scene = app.create_scene(chapter, "Scene", 0).unwrap();
        let first = story_core::FieldId::new();
        let second = story_core::FieldId::new();
        for (id, name) in [(first, "Beat"), (second, "Note")] {
            app.define_custom_field(&story_core::CustomFieldDefinition {
                id,
                name: name.into(),
                field_type: story_core::FieldType::Text,
                required: false,
                default_value: None,
                enum_values: Vec::new(),
                reference_kind: None,
            })
            .unwrap();
        }
        app.set_custom_field(
            scene,
            first,
            &story_core::FieldValue::Text("The promise".into()),
        )
        .unwrap();

        app.rename_custom_field(first, "Turning point").unwrap();
        assert!(app.rename_custom_field(first, "").is_err());
        assert!(app.rename_custom_field(first, "Note").is_err());

        let definitions = app.list_custom_field_definitions().unwrap();
        assert!(
            definitions
                .iter()
                .any(|definition| definition.id == first && definition.name == "Turning point")
        );
        assert!(
            definitions
                .iter()
                .any(|definition| definition.id == second && definition.name == "Note")
        );
        assert_eq!(
            app.scene_custom_field_values(scene)
                .unwrap()
                .into_iter()
                .find(|(definition, _)| definition.id == first)
                .and_then(|(_, value)| value),
            Some(story_core::FieldValue::Text("The promise".into()))
        );

        let reopened = WriterApp::open_project(&project).unwrap();
        assert!(
            reopened
                .list_custom_field_definitions()
                .unwrap()
                .iter()
                .any(|definition| definition.id == first && definition.name == "Turning point")
        );
        assert_eq!(
            reopened
                .scene_custom_field_values(scene)
                .unwrap()
                .into_iter()
                .find(|(definition, _)| definition.id == first)
                .and_then(|(_, value)| value),
            Some(story_core::FieldValue::Text("The promise".into()))
        );
    }

    #[test]
    fn scene_participation_updates_are_atomic_and_validate_unique_pov() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("Novel");
        let mut app = WriterApp::create_project(&project, "Novel").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let scene = app.create_scene(chapter, "Scene", 0).unwrap();
        let mara = app.create_character("Mara").unwrap();
        let orin = app.create_character("Orin").unwrap();
        let absent = app.create_character("Absent").unwrap();
        let original = [
            (mara, ParticipationRole::Major),
            (orin, ParticipationRole::Minor),
        ];
        app.set_scene_characters(scene, &original).unwrap();
        app.record_character_absence(scene, absent, "not present")
            .unwrap();

        assert!(
            app.set_scene_characters(
                scene,
                &[
                    (mara, ParticipationRole::Major),
                    (absent, ParticipationRole::Major),
                ],
            )
            .is_err()
        );
        assert!(
            app.set_scene_characters(
                scene,
                &[
                    (mara, ParticipationRole::Pov),
                    (orin, ParticipationRole::Pov),
                ],
            )
            .is_err()
        );
        assert!(
            app.set_scene_characters(
                scene,
                &[
                    (mara, ParticipationRole::Major),
                    (mara, ParticipationRole::Minor),
                ],
            )
            .is_err()
        );

        let unchanged = app.scene_character_analytics(scene).unwrap();
        assert_eq!(unchanged.len(), 2);
        assert!(
            unchanged
                .iter()
                .any(|(_, name, role)| name == "Mara" && role == "major")
        );
        assert!(
            unchanged
                .iter()
                .any(|(_, name, role)| name == "Orin" && role == "minor")
        );

        app.set_scene_characters(
            scene,
            &[
                (mara, ParticipationRole::Pov),
                (orin, ParticipationRole::Major),
            ],
        )
        .unwrap();
        let updated = app.scene_character_analytics(scene).unwrap();
        assert!(
            updated
                .iter()
                .any(|(_, name, role)| name == "Mara" && role == "pov")
        );
        assert!(
            updated
                .iter()
                .any(|(_, name, role)| name == "Orin" && role == "major")
        );

        app.set_scene_characters(scene, &[(orin, ParticipationRole::Minor)])
            .unwrap();
        let cleared = app.scene_character_analytics(scene).unwrap();
        assert_eq!(cleared.len(), 1);
        assert_eq!(cleared[0].1, "Orin");
        assert_eq!(cleared[0].2, "minor");
    }

    #[test]
    fn git_reactivates_archived_scene_with_original_identity_placement_metadata_and_links() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("Novel");
        let mut app = WriterApp::create_project(&project, "Novel").unwrap();
        let original_chapter = app.create_chapter(None, "Original Chapter", 0).unwrap();
        let later_chapter = app.create_chapter(None, "Later Chapter", 1).unwrap();
        let scene = app.create_scene(original_chapter, "Lost Scene", 0).unwrap();
        let character = app.create_character("Mara").unwrap();
        app.link_character(scene, character, ParticipationRole::Major)
            .unwrap();
        let plotline = app.create_plotline("The Map").unwrap();
        app.set_scene_plotlines(
            scene,
            &[story_core::ScenePlotline {
                plotline_id: plotline,
                role: "advances".into(),
                share_basis_points: None,
            }],
            WordAttributionPolicy::Overlap,
        )
        .unwrap();
        let event = app.add_event("The map is found", "day 1").unwrap();
        app.link_event(scene, event, "depicts").unwrap();

        let mut metadata = app.get_scene(scene).unwrap().scene;
        metadata.synopsis = "Historical synopsis".into();
        metadata.purpose = "Reveal the map".into();
        metadata.goal = "Find the route".into();
        metadata.outcome = "The route is found".into();
        metadata.target_words = Some(850);
        app.update_scene_metadata(&metadata).unwrap();
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), "The original map passage.")
            .unwrap();
        let snapshot = app
            .git_snapshot("Before accidental archive")
            .unwrap()
            .unwrap();

        app.archive_scene(scene).unwrap();
        app.move_scene(scene, later_chapter, 0).unwrap();
        let mut changed = app.get_scene(scene).unwrap().scene;
        changed.synopsis = "Changed after archive".into();
        changed.purpose = "Changed purpose".into();
        app.update_scene_metadata(&changed).unwrap();
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), "Changed prose after archive.")
            .unwrap();

        app.restore_archived_scene_from_git(&snapshot, scene)
            .unwrap();

        let restored = app.get_scene(scene).unwrap();
        assert_eq!(restored.scene.id, scene);
        assert!(!restored.scene.archived);
        assert_eq!(restored.scene.synopsis, "Historical synopsis");
        assert_eq!(restored.scene.purpose, "Reveal the map");
        assert_eq!(restored.scene.goal, "Find the route");
        assert_eq!(restored.scene.outcome, "The route is found");
        assert_eq!(restored.scene.target_words, Some(850));
        assert_eq!(restored.chapter_id, Some(original_chapter));
        assert_eq!(restored.position, Some(0));
        assert_eq!(
            app.load_scene_text(scene).unwrap().0,
            "The original map passage."
        );
        assert_eq!(
            app.store.scene_character_analytics(scene).unwrap(),
            vec![(character.to_string(), "Mara".into(), "major".into())]
        );
        assert_eq!(app.scene_plotline_links(scene).unwrap().len(), 1);
        assert_eq!(
            app.scene_plotline_links(scene).unwrap()[0].plotline_id,
            plotline
        );
        assert_eq!(
            app.scene_event_links(scene).unwrap(),
            vec![(event, "depicts".into())]
        );
        app.validate_project().unwrap();
        let history = app.git_history(10).unwrap();
        assert!(
            history[0]
                .subject
                .contains("Before restoring archived scene")
        );
        drop(app);
        let reopened = WriterApp::open_project(project).unwrap();
        assert_eq!(
            reopened.get_scene(scene).unwrap().chapter_id,
            Some(original_chapter)
        );
        assert_eq!(
            reopened.load_scene_text(scene).unwrap().0,
            "The original map passage."
        );
    }

    #[test]
    fn git_restores_one_nonfiction_content_unit_through_its_journal() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("Book");
        let mut app =
            WriterApp::create_project_with_type(&project, "Field Guide", BookType::Nonfiction)
                .unwrap();
        let chapter = app.create_chapter(None, "Introduction", 0).unwrap();
        let body = app
            .create_content_unit(
                ContentUnitKind::ChapterBody,
                "Introduction prose",
                Some(chapter),
                0,
                None,
            )
            .unwrap();
        let (_, hash) = app.load_content_unit_text(body).unwrap();
        app.save_content_unit_text(body, Some(&hash), "Original chapter text.")
            .unwrap();
        let original = app.git_snapshot("Original chapter body").unwrap().unwrap();
        let (_, hash) = app.load_content_unit_text(body).unwrap();
        app.save_content_unit_text(body, Some(&hash), "Current chapter revision.")
            .unwrap();

        app.restore_content_unit_from_git(&original, body).unwrap();
        assert_eq!(
            app.load_content_unit_text(body).unwrap().0,
            "Original chapter text."
        );
        let history = app.git_history(10).unwrap();
        assert_eq!(history.len(), 2);
        assert!(history[0].subject.contains("Before restoring content unit"));
        assert!(
            app.restore_content_unit_from_git("not-a-commit", body)
                .is_err()
        );
    }

    #[test]
    fn git_snapshot_restores_complete_project_to_new_relocatable_directory() {
        let root = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(root.path().join("Original"), "Novel").unwrap();
        let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
        let scene = app.create_scene(chapter, "Opening", 0).unwrap();
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), "A restored passage.")
            .unwrap();
        let commit = app.git_snapshot("Initial complete state").unwrap().unwrap();

        let restored_path = root.path().join("Restored");
        let files =
            WriterApp::restore_git_snapshot(app.store.project_root(), &commit, &restored_path)
                .unwrap();
        assert!(files.iter().any(|path| path == Path::new("project.toml")));
        let restored = WriterApp::open_project(&restored_path).unwrap();
        assert_eq!(restored.get_project().unwrap().title, "Novel");
        assert_eq!(
            restored.load_scene_text(scene).unwrap().0,
            "A restored passage."
        );

        let duplicate =
            WriterApp::restore_git_snapshot(app.store.project_root(), &commit, &restored_path);
        assert!(duplicate.is_err());
        assert_eq!(
            restored.load_scene_text(scene).unwrap().0,
            "A restored passage."
        );
    }

    #[test]
    fn outline_batch_duplication_archives_earlier_copies_if_a_later_copy_fails() {
        let directory = tempfile::tempdir().unwrap();
        let project = directory.path().join("Batch Duplicate");
        let mut app = WriterApp::create_project(&project, "Batch Duplicate").unwrap();
        let first = app.create_book_scene("First", 0).unwrap();
        let second = app.create_book_scene("Second", 1).unwrap();
        for (scene, text) in [(first, "First source."), (second, "Second source.")] {
            let (_, hash) = app.load_scene_text(scene).unwrap();
            app.save_scene_text(scene, Some(&hash), text).unwrap();
        }

        // Fail only the second copy after the first has committed. This models
        // a storage constraint/write failure that survives source preflight.
        let connection = rusqlite::Connection::open(project.join("story.db")).unwrap();
        connection
            .execute_batch(
                "CREATE TRIGGER reject_second_scene_copy BEFORE INSERT ON scene
                 WHEN NEW.title='Second (copy)' BEGIN
                   SELECT RAISE(ABORT,'injected later-copy failure');
                 END;",
            )
            .unwrap();
        drop(connection);

        let error = app
            .duplicate_outline_items(&[
                story_storage::OutlineItemIdentity::Scene(first),
                story_storage::OutlineItemIdentity::Scene(second),
            ])
            .unwrap_err()
            .to_string();
        assert!(error.contains("recoverable Removed Documents"), "{error}");
        let active = app.store.list_scenes(false).unwrap();
        assert_eq!(active.len(), 2, "no partial duplicate remains active");
        assert!(active.iter().any(|record| record.scene.id == first));
        assert!(active.iter().any(|record| record.scene.id == second));
        assert_eq!(app.load_scene_text(first).unwrap().0, "First source.");
        assert_eq!(app.load_scene_text(second).unwrap().0, "Second source.");

        let archived = app.store.list_scenes(true).unwrap();
        let rollback_copy = archived
            .iter()
            .find(|record| record.scene.title == "First (copy)")
            .expect("compensated copy remains recoverable");
        assert!(rollback_copy.scene.archived);
        assert_eq!(
            app.load_scene_text(rollback_copy.scene.id).unwrap().0,
            "First source."
        );
    }

    #[test]
    fn git_restore_preview_is_read_only_and_in_place_restore_recovers_project_state() {
        let directory = tempfile::tempdir().unwrap();
        let project = directory.path().join("Novel");
        let mut app = WriterApp::create_project(&project, "Novel").unwrap();
        let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
        let scene = app.create_scene(chapter, "Opening", 0).unwrap();
        let mut metadata = app.get_scene(scene).unwrap().scene;
        metadata.synopsis = "Historical synopsis".into();
        metadata.purpose = "Establish the mystery".into();
        app.update_scene_metadata(&metadata).unwrap();
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), "First committed prose.")
            .unwrap();
        let first = app.git_snapshot("First draft").unwrap().unwrap();

        let second_scene = app.create_scene(chapter, "Later Scene", 1).unwrap();
        let (_, hash) = app.load_scene_text(second_scene).unwrap();
        app.save_scene_text(second_scene, Some(&hash), "Second scene prose.")
            .unwrap();
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), "Changed prose.")
            .unwrap();
        app.git_snapshot("Changed draft").unwrap().unwrap();
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), "Unsnapshotted current prose.")
            .unwrap();
        std::fs::write(project.join(".gitignore"), "author-specific ignore rules\n").unwrap();

        let preview = app.preview_git_restore(&first).unwrap();
        assert!(
            preview
                .changes
                .iter()
                .any(|change| { change.status == "removed" && change.path.ends_with(".md") })
        );
        assert_eq!(app.list_scenes(false).unwrap().len(), 2);
        assert_eq!(
            app.load_scene_text(scene).unwrap().0,
            "Unsnapshotted current prose."
        );
        assert!(preview.working_tree_changes.iter().any(|change| {
            change.status == "changed" && change.path == format!("manuscript/{scene}.md")
        }));
        assert_eq!(
            std::fs::read_to_string(project.join(".gitignore")).unwrap(),
            "author-specific ignore rules\n"
        );

        let applied = app.restore_git_snapshot_in_place(&first).unwrap();
        assert_eq!(applied.commit_id, first);
        let active = app.list_scenes(false).unwrap();
        assert_eq!(active.len(), 1);
        assert_eq!(active[0].scene.id, scene);
        assert_eq!(active[0].scene.synopsis, "Historical synopsis");
        assert_eq!(active[0].scene.purpose, "Establish the mystery");
        assert_eq!(active[0].chapter_id, Some(chapter));
        assert_eq!(
            app.load_scene_text(scene).unwrap().0,
            "First committed prose."
        );
        assert!(
            app.git_history(10)
                .unwrap()
                .iter()
                .any(|commit| commit.subject.contains("Safety snapshot before restore"))
        );
        app.validate_project().unwrap();
        drop(app);
        let reopened = WriterApp::open_project(&project).unwrap();
        assert_eq!(reopened.list_scenes(false).unwrap().len(), 1);
        assert_eq!(
            reopened.load_scene_text(scene).unwrap().0,
            "First committed prose."
        );
        reopened.validate_project().unwrap();
    }

    #[test]
    fn compile_artifact_exposes_portable_markdown_and_source_map() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(dir.path().join("Novel"), "A Novel").unwrap();
        app.set_project_language("it-IT").unwrap();
        let chapter = app.create_chapter(None, "Opening", 0).unwrap();
        let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
        app.set_scene_language(scene, Some("fr-FR")).unwrap();
        let chapter_prose = app
            .create_content_unit(
                ContentUnitKind::ChapterBody,
                "Chapter prose",
                Some(chapter),
                0,
                None,
            )
            .unwrap();
        app.set_content_unit_language(chapter_prose, Some("ko-KR"))
            .unwrap();
        let (_, prose_hash) = app.load_content_unit_text(chapter_prose).unwrap();
        app.save_content_unit_text(chapter_prose, Some(&prose_hash), "한국어")
            .unwrap();
        let (_, expected) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&expected), "Élodie arrives.")
            .unwrap();
        app.tag_passage_language(scene, 8, 15, "it-IT").unwrap();
        let artifact = app
            .compile_artifact(story_document::CompileFormat::Markdown, false)
            .unwrap();
        let markdown = String::from_utf8(artifact.bytes).unwrap();
        assert!(markdown.starts_with("---\nlang: it-IT\n---"));
        assert!(markdown.contains("::: {lang=fr-FR}"));
        assert!(markdown.contains("::: {lang=ko-KR}"));
        assert!(markdown.contains("## Opening"));
        assert!(
            !markdown.contains("### Arrival"),
            "the approved default hides Scene headings without removing Scene prose"
        );
        assert!(markdown.contains("Élodie [arrives]"));
        assert!(markdown.contains("[arrives]{lang=it-IT}"));
        assert_eq!(artifact.source_map.len(), 2);
        assert!(
            artifact
                .source_map
                .iter()
                .any(|entry| entry.source_entity_id == scene.to_string())
        );
        let plain = app
            .compile_artifact(story_document::CompileFormat::PlainText, false)
            .unwrap();
        let plain = String::from_utf8(plain.bytes).unwrap();
        assert!(plain.contains("Élodie arrives."));
        assert!(!plain.contains("{lang=it-IT}"));
    }

    #[test]
    fn scoped_print_artifacts_include_only_captured_documents_or_selection() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(dir.path().join("Novel"), "A Novel").unwrap();
        let chapter = app.create_chapter(None, "Opening", 0).unwrap();
        let first = app.create_scene(chapter, "Arrival", 0).unwrap();
        let second = app.create_scene(chapter, "Departure", 1).unwrap();
        let (_, first_hash) = app.load_scene_text(first).unwrap();
        app.save_scene_text(first, Some(&first_hash), "Only the arrival is selected.")
            .unwrap();
        let (_, second_hash) = app.load_scene_text(second).unwrap();
        app.save_scene_text(
            second,
            Some(&second_hash),
            "The departure remains elsewhere.",
        )
        .unwrap();

        let scope = std::collections::BTreeSet::from([first.to_string()]);
        let current_document = app
            .compile_artifact_for_source_ids(
                story_document::CompileFormat::Markdown,
                false,
                story_document::BookDesign::default().profile(),
                &scope,
            )
            .unwrap();
        let current_document = String::from_utf8(current_document.bytes).unwrap();
        assert!(current_document.contains("Only the arrival is selected."));
        assert!(!current_document.contains("The departure remains elsewhere."));

        let continuous_scope =
            std::collections::BTreeSet::from([first.to_string(), second.to_string()]);
        let continuous = app
            .compile_artifact_for_source_ids(
                story_document::CompileFormat::Markdown,
                false,
                story_document::BookDesign::default().profile(),
                &continuous_scope,
            )
            .unwrap();
        let continuous = String::from_utf8(continuous.bytes).unwrap();
        assert!(continuous.contains("Only the arrival is selected."));
        assert!(continuous.contains("The departure remains elsewhere."));

        let selection = app
            .compile_artifact_from_selection(
                story_document::CompileFormat::Markdown,
                &first.to_string(),
                "Arrival",
                "A captured selection.",
                story_document::BookDesign::default().profile(),
            )
            .unwrap();
        let selection = String::from_utf8(selection.bytes).unwrap();
        assert!(selection.contains("A captured selection."));
        assert!(!selection.contains("Only the arrival is selected."));
        assert!(!selection.contains("The departure remains elsewhere."));
        assert_eq!(
            app.load_scene_text(first).unwrap().0,
            "Only the arrival is selected."
        );
    }

    #[test]
    fn custom_scene_metadata_stays_private_when_manuscript_is_compiled() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(dir.path().join("Novel"), "A Novel").unwrap();
        let chapter = app.create_chapter(None, "Opening", 0).unwrap();
        let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
        let field = story_core::FieldId::new();
        app.define_custom_field(&CustomFieldDefinition {
            id: field,
            name: "Private author notes".into(),
            field_type: FieldType::LongText,
            required: false,
            default_value: None,
            enum_values: Vec::new(),
            reference_kind: None,
        })
        .unwrap();
        app.set_custom_field(
            scene,
            field,
            &FieldValue::Text("Do not reveal the surprise ending".into()),
        )
        .unwrap();
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), "The visitor entered quietly.")
            .unwrap();

        for format in [
            story_document::CompileFormat::Markdown,
            story_document::CompileFormat::PlainText,
        ] {
            let artifact = app.compile_artifact(format, false).unwrap();
            let output = String::from_utf8(artifact.bytes).unwrap();
            assert!(output.contains("The visitor entered quietly."));
            assert!(!output.contains("Private author notes"));
            assert!(!output.contains("Do not reveal the surprise ending"));
        }
    }

    #[test]
    fn book_custom_metadata_resolves_compiler_variables_without_mutating_source() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("Book Metadata");
        let mut app = WriterApp::create_project(&project, "A Novel").unwrap();
        let book = app.get_project().unwrap().id;
        let field = FieldId::new();
        app.define_custom_field_for_owners(
            &CustomFieldDefinition {
                id: field,
                name: "cover-artist".into(),
                field_type: FieldType::Text,
                required: false,
                default_value: None,
                enum_values: Vec::new(),
                reference_kind: None,
            },
            &[CustomFieldOwnerKind::Book],
        )
        .unwrap();
        app.set_custom_field_for_owner(
            CustomFieldOwner::Book(book),
            field,
            &FieldValue::Text("Alfred Artist".into()),
        )
        .unwrap();
        let chapter = app.create_chapter(None, "Copyright", 0).unwrap();
        let scene = app.create_scene(chapter, "Title page", 0).unwrap();
        let source = "Cover art: <$cover-artist>";
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), source).unwrap();
        let artifact = app
            .compile_artifact(story_document::CompileFormat::Markdown, false)
            .unwrap();
        let output = String::from_utf8(artifact.bytes).unwrap();
        assert!(output.contains("Cover art: Alfred Artist"), "{output}");
        assert!(!output.contains("<$cover-artist>"), "{output}");
        assert_eq!(app.load_scene_text(scene).unwrap().0, source);
        drop(app);
        let reopened = WriterApp::open_project(project).unwrap();
        let artifact = reopened
            .compile_artifact(story_document::CompileFormat::Markdown, false)
            .unwrap();
        assert!(
            String::from_utf8(artifact.bytes)
                .unwrap()
                .contains("Cover art: Alfred Artist")
        );
    }

    #[test]
    fn standard_book_publication_fields_are_idempotent_and_resolve_from_shared_metadata() {
        let directory = tempfile::tempdir().unwrap();
        let project_path = directory.path().join("Book Publication Fields");
        let mut app = WriterApp::create_project(&project_path, "A Novel").unwrap();
        let book = app.get_project().unwrap().id;
        assert!(
            app.custom_field_definitions_for_owner(CustomFieldOwnerKind::Book)
                .unwrap()
                .is_empty()
        );

        let created = app.ensure_standard_book_publication_fields().unwrap();
        assert_eq!(
            created,
            [
                "sub-title",
                "publication-date",
                "publication-year",
                "publisher-imprint",
                "publisher-details",
                "isbn",
                "edition",
                "copyright-holder",
                "rights-statement",
                "disclaimer",
            ]
        );
        assert!(
            app.ensure_standard_book_publication_fields()
                .unwrap()
                .is_empty()
        );
        let fields = app
            .custom_field_values_for_owner(CustomFieldOwner::Book(book))
            .unwrap();
        assert_eq!(fields.len(), 10);
        let field_id = |name: &str| {
            fields
                .iter()
                .find(|(definition, _)| definition.name == name)
                .map(|(definition, _)| definition.id)
                .unwrap()
        };
        app.set_custom_field_for_owner(
            CustomFieldOwner::Book(book),
            field_id("sub-title"),
            &FieldValue::Text("The Long Journey".into()),
        )
        .unwrap();
        app.set_custom_field_for_owner(
            CustomFieldOwner::Book(book),
            field_id("publication-year"),
            &FieldValue::Integer(2026),
        )
        .unwrap();
        let chapter = app.create_chapter(None, "Front Matter", 0).unwrap();
        let scene = app.create_scene(chapter, "Title page", 0).unwrap();
        let source = "<$sub-title> · <$publication-year>";
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), source).unwrap();
        let compiled = app
            .compile_artifact(story_document::CompileFormat::Markdown, false)
            .unwrap();
        assert!(
            String::from_utf8(compiled.bytes)
                .unwrap()
                .contains("The Long Journey · 2026")
        );
        assert_eq!(app.load_scene_text(scene).unwrap().0, source);

        drop(app);
        let reopened = WriterApp::open_project(&project_path).unwrap();
        let persisted = reopened
            .custom_field_values_for_owner(CustomFieldOwner::Book(book))
            .unwrap();
        assert!(persisted.iter().any(|(definition, value)| {
            definition.name == "sub-title"
                && value == &Some(FieldValue::Text("The Long Journey".into()))
        }));
        assert!(persisted.iter().any(|(definition, value)| {
            definition.name == "publication-year" && value == &Some(FieldValue::Integer(2026))
        }));
    }

    #[test]
    fn standard_character_gender_choices_use_shared_metadata_and_remain_optional() {
        let directory = tempfile::tempdir().unwrap();
        let project_path = directory.path().join("Character Gender Metadata");
        let mut app = WriterApp::create_project(&project_path, "A Novel").unwrap();
        let first = app.create_character("Mara Vale").unwrap();
        let second = app.create_character("Eli Orin").unwrap();

        assert!(app.ensure_standard_character_gender_field().unwrap());
        assert!(!app.ensure_standard_character_gender_field().unwrap());
        let field = app
            .custom_field_definitions_for_owner(CustomFieldOwnerKind::Character)
            .unwrap()
            .into_iter()
            .find(|field| field.name == "Gender")
            .expect("standard optional Gender metadata is available to Characters");
        assert_eq!(field.field_type, FieldType::Enum);
        assert!(!field.required);
        assert_eq!(field.enum_values, vec!["Male", "Female", "Other"]);
        assert_eq!(field.default_value, None);
        for character in [first, second] {
            assert_eq!(
                app.custom_field_values_for_owner(CustomFieldOwner::Character(character))
                    .unwrap()
                    .into_iter()
                    .find(|(definition, _)| definition.id == field.id)
                    .and_then(|(_, value)| value),
                None
            );
        }
        app.set_custom_field_for_owner(
            CustomFieldOwner::Character(first),
            field.id,
            &FieldValue::Enum("Female".into()),
        )
        .unwrap();
        let third = app.create_character("Noa").unwrap();
        assert_eq!(
            app.custom_field_values_for_owner(CustomFieldOwner::Character(third))
                .unwrap()
                .into_iter()
                .find(|(definition, _)| definition.id == field.id)
                .and_then(|(_, value)| value),
            None
        );
        drop(app);

        let reopened = WriterApp::open_project(&project_path).unwrap();
        assert_eq!(
            reopened
                .custom_field_values_for_owner(CustomFieldOwner::Character(first))
                .unwrap()
                .into_iter()
                .find(|(definition, _)| definition.id == field.id)
                .and_then(|(_, value)| value),
            Some(FieldValue::Enum("Female".into()))
        );
    }

    #[test]
    fn standard_character_dossier_fields_reuse_optional_typed_metadata() {
        let directory = tempfile::tempdir().unwrap();
        let project_path = directory.path().join("Character Dossier Fields");
        let mut app = WriterApp::create_project(&project_path, "A Novel").unwrap();
        let character = app.create_character("Mara Vale").unwrap();
        let created = app.ensure_standard_character_dossier_fields().unwrap();
        assert_eq!(created.len(), 11);
        assert!(
            app.ensure_standard_character_dossier_fields()
                .unwrap()
                .is_empty()
        );

        let expected = [
            ("Gender", FieldType::Enum),
            ("Age / age range", FieldType::Text),
            ("Pronunciation", FieldType::Text),
            ("Initials", FieldType::Text),
            ("Pronouns", FieldType::Text),
            ("Occupation / function", FieldType::LongText),
            ("Personality", FieldType::LongText),
            ("Birthplace / origin", FieldType::LongText),
            ("Family situation", FieldType::LongText),
            ("Education", FieldType::LongText),
            ("Formative experience", FieldType::LongText),
        ];
        let definitions = app
            .custom_field_definitions_for_owner(CustomFieldOwnerKind::Character)
            .unwrap();
        for (name, field_type) in expected {
            let field = definitions
                .iter()
                .find(|field| field.name == name)
                .expect("standard dossier field is available");
            assert_eq!(field.field_type, field_type);
            assert!(!field.required);
        }
        let pronouns = definitions
            .iter()
            .find(|field| field.name == "Pronouns")
            .unwrap();
        app.set_custom_field_for_owner(
            CustomFieldOwner::Character(character),
            pronouns.id,
            &FieldValue::Text("she/her".into()),
        )
        .unwrap();
        drop(app);
        let reopened = WriterApp::open_project(&project_path).unwrap();
        let persisted = reopened
            .custom_field_values_for_owner(CustomFieldOwner::Character(character))
            .unwrap();
        assert!(persisted.iter().any(|(field, value)| {
            field.name == "Pronouns" && value == &Some(FieldValue::Text("she/her".into()))
        }));
    }

    #[test]
    fn standard_gender_choices_extend_legacy_schema_without_removing_existing_values() {
        let directory = tempfile::tempdir().unwrap();
        let mut app =
            WriterApp::create_project(directory.path().join("Legacy Gender"), "A Novel").unwrap();
        let character = app.create_character("Mara Vale").unwrap();
        let legacy = CustomFieldDefinition {
            id: FieldId::new(),
            name: "Gender".into(),
            field_type: FieldType::Enum,
            required: false,
            default_value: Some(FieldValue::Enum("Unspecified".into())),
            enum_values: vec!["Unspecified".into(), "Woman".into(), "Man".into()],
            reference_kind: None,
        };
        app.define_custom_field_for_owners(&legacy, &[CustomFieldOwnerKind::Character])
            .unwrap();
        app.set_custom_field_for_owner(
            CustomFieldOwner::Character(character),
            legacy.id,
            &FieldValue::Enum("Woman".into()),
        )
        .unwrap();

        assert!(app.ensure_standard_character_gender_field().unwrap());
        let updated = app
            .custom_field_definitions_for_owner(CustomFieldOwnerKind::Character)
            .unwrap()
            .into_iter()
            .find(|field| field.id == legacy.id)
            .unwrap();
        assert!(updated.enum_values.iter().any(|value| value == "Woman"));
        assert!(updated.enum_values.iter().any(|value| value == "Man"));
        assert!(!updated.required);
        assert_eq!(updated.default_value, None);
        for standard in ["Male", "Female", "Other"] {
            assert!(updated.enum_values.iter().any(|value| value == standard));
        }
        assert_eq!(
            app.custom_field_values_for_owner(CustomFieldOwner::Character(character))
                .unwrap()
                .into_iter()
                .find(|(definition, _)| definition.id == legacy.id)
                .and_then(|(_, value)| value),
            Some(FieldValue::Enum("Woman".into())),
            "ensuring the standard field must preserve existing author metadata"
        );
        let later_character = app.create_character("Eli Vale").unwrap();
        assert_eq!(
            app.custom_field_values_for_owner(CustomFieldOwner::Character(later_character))
                .unwrap()
                .into_iter()
                .find(|(definition, _)| definition.id == legacy.id)
                .and_then(|(_, value)| value),
            None,
            "legacy Unspecified must not seed a non-empty value on new characters"
        );
    }

    #[test]
    fn standard_book_publication_fields_reject_name_conflicts_without_partial_changes() {
        let directory = tempfile::tempdir().unwrap();
        let mut app =
            WriterApp::create_project(directory.path().join("Conflict"), "A Novel").unwrap();
        app.define_custom_field(&CustomFieldDefinition {
            id: FieldId::new(),
            name: "isbn".into(),
            field_type: FieldType::Text,
            required: false,
            default_value: None,
            enum_values: Vec::new(),
            reference_kind: None,
        })
        .unwrap();
        let error = app.ensure_standard_book_publication_fields().unwrap_err();
        assert!(error.to_string().contains("isbn"));
        assert!(
            app.custom_field_definitions_for_owner(CustomFieldOwnerKind::Book)
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn archived_book_publication_field_is_not_silently_recreated() {
        let directory = tempfile::tempdir().unwrap();
        let mut app =
            WriterApp::create_project(directory.path().join("Archived Field"), "A Novel").unwrap();
        let field = FieldId::new();
        app.define_custom_field(&CustomFieldDefinition {
            id: field,
            name: "isbn".into(),
            field_type: FieldType::Text,
            required: false,
            default_value: None,
            enum_values: Vec::new(),
            reference_kind: None,
        })
        .unwrap();
        app.archive_custom_field(field).unwrap();

        let error = app.ensure_standard_book_publication_fields().unwrap_err();
        assert!(error.to_string().contains("isbn"));
        assert!(
            app.custom_field_definitions_for_owner(CustomFieldOwnerKind::Book)
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            app.list_archived_custom_field_definitions()
                .unwrap()
                .iter()
                .map(|definition| definition.name.as_str())
                .collect::<Vec<_>>(),
            ["isbn"]
        );
    }

    #[test]
    fn generated_epub_text_is_scanned_after_xml_entity_decoding_with_language_context() {
        use std::io::Write;

        let mut buffer = std::io::Cursor::new(Vec::new());
        {
            let mut archive = zip::ZipWriter::new(&mut buffer);
            archive
                .start_file("EPUB/chapter.xhtml", zip::write::FileOptions::default())
                .unwrap();
            archive
                .write_all(
                    b"<html xmlns=\"http://www.w3.org/1999/xhtml\"><body><p>A&#x200B;B</p><p>Oui&#x00A0;: bonjour</p></body></html>",
                )
                .unwrap();
            archive.finish().unwrap();
        }
        let mut artifact = story_document::CompileArtifact {
            format: story_document::CompileFormat::Epub,
            media_type: story_document::CompileFormat::Epub.media_type(),
            bytes: buffer.into_inner(),
            source_map: Vec::new(),
            auxiliary_files: Vec::new(),
            diagnostics: Vec::new(),
        };

        validate_generated_unicode(&mut artifact, Some("fr-FR")).unwrap();

        let zero_width = artifact
            .diagnostics
            .iter()
            .find(|diagnostic| diagnostic.code == "generated-u200b")
            .unwrap();
        assert_eq!(zero_width.category, "generated-text-unicode-hygiene");
        assert_eq!(
            zero_width.generated_file.as_deref(),
            Some("EPUB/chapter.xhtml")
        );
        assert!(zero_width.generated_line.is_some());
        assert_eq!(
            zero_width.severity,
            story_document::DiagnosticSeverity::Warning
        );
        assert!(
            !artifact
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "generated-u00a0"),
            "French non-breaking punctuation must remain language-aware"
        );
    }

    #[test]
    fn generated_unicode_validation_does_not_claim_binary_formats_were_inspected() {
        let mut artifact = story_document::CompileArtifact {
            format: story_document::CompileFormat::Mobi,
            media_type: story_document::CompileFormat::Mobi.media_type(),
            bytes: b"binary publication payload".to_vec(),
            source_map: Vec::new(),
            auxiliary_files: Vec::new(),
            diagnostics: Vec::new(),
        };

        validate_generated_unicode_with_extractors(
            &mut artifact,
            Some("en-GB"),
            std::ffi::OsStr::new("wide-missing-pdftotext-test-utility"),
            std::ffi::OsStr::new("wide-missing-ebook-convert-test-utility"),
        )
        .unwrap();

        let status = artifact.diagnostics.first().unwrap();
        assert_eq!(status.code, "generated-text-validation-unavailable");
        assert_eq!(
            status.severity,
            story_document::DiagnosticSeverity::Information
        );
        assert!(status.message.contains("MOBI text was not inspected"));
        assert!(status.message.contains("ebook-convert"));
    }

    #[test]
    fn generated_rtf_text_is_scanned_with_the_shared_unicode_policy() {
        let bytes = br#"{\rtf1\ansi\ansicpg1252 Before\u8203?After}"#;
        let mut artifact = story_document::CompileArtifact {
            format: story_document::CompileFormat::Rtf,
            media_type: story_document::CompileFormat::Rtf.media_type(),
            bytes: bytes.to_vec(),
            source_map: Vec::new(),
            auxiliary_files: Vec::new(),
            diagnostics: Vec::new(),
        };

        validate_generated_unicode(&mut artifact, Some("en-GB")).unwrap();

        let finding = artifact
            .diagnostics
            .iter()
            .find(|diagnostic| diagnostic.code == "generated-u200b")
            .expect("RTF output is decoded before applying the shared Unicode scanner");
        assert_eq!(finding.generated_file.as_deref(), Some("generated.rtf"));
        assert!(finding.generated_line.is_some());
        assert_eq!(artifact.bytes, bytes);
    }

    #[cfg(unix)]
    #[test]
    fn generated_kindle_text_uses_only_the_supplied_local_converter_and_private_staging() {
        use std::os::unix::fs::PermissionsExt;

        let directory = tempfile::tempdir().unwrap();
        let converter = directory.path().join("ebook-convert");
        std::fs::write(
            &converter,
            "#!/bin/sh\ntest -f \"$1\" || exit 2\nprintf 'A\\342\\200\\213B' > \"$2\"\n",
        )
        .unwrap();
        let mut permissions = std::fs::metadata(&converter).unwrap().permissions();
        permissions.set_mode(0o755);
        std::fs::set_permissions(&converter, permissions).unwrap();

        let mut artifact = story_document::CompileArtifact {
            format: story_document::CompileFormat::Mobi,
            media_type: story_document::CompileFormat::Mobi.media_type(),
            bytes: b"synthetic MOBI bytes".to_vec(),
            source_map: Vec::new(),
            auxiliary_files: Vec::new(),
            diagnostics: Vec::new(),
        };
        validate_generated_unicode_with_extractors(
            &mut artifact,
            Some("en-GB"),
            std::ffi::OsStr::new("wide-missing-pdftotext-test-utility"),
            converter.as_os_str(),
        )
        .unwrap();

        let finding = artifact
            .diagnostics
            .iter()
            .find(|diagnostic| diagnostic.code == "generated-u200b")
            .expect("extracted Kindle text uses the shared Unicode scanner");
        assert_eq!(finding.generated_file.as_deref(), Some("generated.mobi"));
    }

    #[cfg(unix)]
    #[test]
    fn failed_kindle_inspection_is_reported_without_discarding_the_publication() {
        use std::os::unix::fs::PermissionsExt;

        let directory = tempfile::tempdir().unwrap();
        let converter = directory.path().join("ebook-convert");
        std::fs::write(&converter, "#!/bin/sh\nexit 3\n").unwrap();
        let mut permissions = std::fs::metadata(&converter).unwrap().permissions();
        permissions.set_mode(0o755);
        std::fs::set_permissions(&converter, permissions).unwrap();

        let original_bytes = b"generated Kindle publication".to_vec();
        let mut artifact = story_document::CompileArtifact {
            format: story_document::CompileFormat::Azw3,
            media_type: story_document::CompileFormat::Azw3.media_type(),
            bytes: original_bytes.clone(),
            source_map: Vec::new(),
            auxiliary_files: Vec::new(),
            diagnostics: Vec::new(),
        };
        validate_generated_unicode_with_extractors(
            &mut artifact,
            Some("en-GB"),
            std::ffi::OsStr::new("wide-missing-pdftotext-test-utility"),
            converter.as_os_str(),
        )
        .unwrap();

        let status = artifact.diagnostics.first().unwrap();
        assert_eq!(status.code, "generated-text-validation-unavailable");
        assert!(status.message.contains("ebook-convert"));
        assert!(status.message.contains("could not read the artifact"));
        assert_eq!(artifact.bytes, original_bytes);
    }

    #[test]
    fn generated_kindle_text_round_trips_through_local_calibre_when_available() {
        use std::process::{Command, Stdio};

        if Command::new("pandoc").arg("--version").output().is_err()
            || Command::new("ebook-convert")
                .arg("--version")
                .output()
                .is_err()
        {
            return;
        }
        let directory = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let scene = app.create_scene(chapter, "Scene", 0).unwrap();
        let expected_hash = app.load_scene_text(scene).unwrap().1;
        app.save_scene_text(
            scene,
            Some(&expected_hash),
            "The tiny lighthouse manuscript is ready.",
        )
        .unwrap();
        let epub = app
            .compile_artifact(story_document::CompileFormat::Epub, false)
            .unwrap();
        let source = directory.path().join("source.epub");
        let config = directory.path().join("calibre-config");
        std::fs::create_dir(&config).unwrap();
        std::fs::write(&source, epub.bytes).unwrap();
        for (format, extension) in [
            (story_document::CompileFormat::Azw3, "azw3"),
            (story_document::CompileFormat::Mobi, "mobi"),
        ] {
            let output_path = directory.path().join(format!("converted.{extension}"));
            let conversion = Command::new("ebook-convert")
                .arg(&source)
                .arg(&output_path)
                .env("CALIBRE_CONFIG_DIRECTORY", &config)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .expect("start local Calibre conversion");
            assert!(
                conversion.success(),
                "local Calibre EPUB-to-{} conversion failed",
                extension.to_ascii_uppercase()
            );

            let bytes = std::fs::read(output_path).unwrap();
            let payloads = generated_text_payloads_with_extractors(
                format,
                &bytes,
                std::ffi::OsStr::new("wide-missing-pdftotext-test-utility"),
                std::ffi::OsStr::new("ebook-convert"),
            )
            .unwrap();
            assert_eq!(payloads.len(), 1);
            assert!(payloads[0].1.contains("The tiny lighthouse manuscript"));
        }
    }

    #[test]
    fn generated_rtf_compilation_scans_the_actual_rendered_artifact() {
        if std::process::Command::new("pandoc")
            .arg("--version")
            .output()
            .is_err()
        {
            return;
        }
        let directory = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let scene = app.create_scene(chapter, "Scene", 0).unwrap();
        let expected_hash = app.load_scene_text(scene).unwrap().1;
        app.save_scene_text(scene, Some(&expected_hash), "A\u{200b}B")
            .unwrap();

        let artifact = app
            .compile_artifact(story_document::CompileFormat::Rtf, false)
            .unwrap();
        assert!(artifact.bytes.starts_with(b"{\\rtf"));
        assert!(artifact.diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "generated-u200b"
                && diagnostic.generated_file.as_deref() == Some("generated.rtf")
        }));
    }

    #[test]
    fn generated_docx_and_odt_scan_rendered_xml_without_mutating_prose() {
        if std::process::Command::new("pandoc")
            .arg("--version")
            .output()
            .is_err()
        {
            return;
        }
        let directory = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let scene = app.create_scene(chapter, "Scene", 0).unwrap();
        let (_, expected_hash) = app.load_scene_text(scene).unwrap();
        let source = "Before\u{200b}After";
        app.save_scene_text(scene, Some(&expected_hash), source)
            .unwrap();

        for (format, generated_file) in [
            (story_document::CompileFormat::Docx, "word/document.xml"),
            (story_document::CompileFormat::Odt, "content.xml"),
        ] {
            let artifact = app.compile_artifact(format, false).unwrap();
            assert!(
                artifact.diagnostics.iter().any(|diagnostic| {
                    diagnostic.code == "generated-u200b"
                        && diagnostic.generated_file.as_deref() == Some(generated_file)
                        && diagnostic.generated_line.is_some()
                }),
                "{format:?} output did not expose the U+200B finding"
            );
            assert_eq!(app.load_scene_text(scene).unwrap().0, source);
        }
    }

    #[cfg(unix)]
    #[test]
    fn generated_pdf_text_is_validated_with_the_optional_local_extractor() {
        use std::os::unix::fs::PermissionsExt;

        let directory = tempfile::tempdir().unwrap();
        let extractor = directory.path().join("pdftotext");
        std::fs::write(
            &extractor,
            "#!/bin/sh\ncat >/dev/null\nprintf 'A\\342\\200\\213B'\n",
        )
        .unwrap();
        let mut permissions = std::fs::metadata(&extractor).unwrap().permissions();
        permissions.set_mode(0o755);
        std::fs::set_permissions(&extractor, permissions).unwrap();

        let mut artifact = story_document::CompileArtifact {
            format: story_document::CompileFormat::Pdf,
            media_type: story_document::CompileFormat::Pdf.media_type(),
            bytes: b"%PDF synthetic input".to_vec(),
            source_map: Vec::new(),
            auxiliary_files: Vec::new(),
            diagnostics: Vec::new(),
        };
        validate_generated_unicode_with_pdf_extractor(
            &mut artifact,
            Some("en-GB"),
            extractor.as_os_str(),
        )
        .unwrap();

        let finding = artifact
            .diagnostics
            .iter()
            .find(|diagnostic| diagnostic.code == "generated-u200b")
            .expect("extracted PDF text is checked by the shared Unicode scanner");
        assert_eq!(finding.generated_file.as_deref(), Some("generated.pdf"));
        assert!(finding.generated_line.is_some());
    }

    #[test]
    fn generated_pdf_text_reports_an_unavailable_optional_extractor() {
        let mut artifact = story_document::CompileArtifact {
            format: story_document::CompileFormat::Pdf,
            media_type: story_document::CompileFormat::Pdf.media_type(),
            bytes: b"%PDF synthetic input".to_vec(),
            source_map: Vec::new(),
            auxiliary_files: Vec::new(),
            diagnostics: Vec::new(),
        };
        validate_generated_unicode_with_pdf_extractor(
            &mut artifact,
            Some("en-GB"),
            std::ffi::OsStr::new("wide-missing-pdftotext-test-utility"),
        )
        .unwrap();

        let status = artifact.diagnostics.first().unwrap();
        assert_eq!(status.code, "generated-text-validation-unavailable");
        assert!(status.message.contains("pdftotext utility is unavailable"));
    }

    #[test]
    fn rendered_html_artifact_receives_generated_text_hygiene_diagnostics() {
        if std::process::Command::new("pandoc")
            .arg("--version")
            .output()
            .is_err()
        {
            return;
        }
        let directory = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let scene = app.create_scene(chapter, "Scene", 0).unwrap();
        let expected_hash = app.load_scene_text(scene).unwrap().1;
        app.save_scene_text(scene, Some(&expected_hash), "A\u{200b}B")
            .unwrap();

        for format in [
            story_document::CompileFormat::Html,
            story_document::CompileFormat::Epub,
            story_document::CompileFormat::Docx,
            story_document::CompileFormat::Odt,
        ] {
            let artifact = app.compile_artifact(format, false).unwrap();
            assert!(
                artifact
                    .diagnostics
                    .iter()
                    .any(|diagnostic| diagnostic.code == "generated-u200b"
                        && diagnostic.category == "generated-text-unicode-hygiene"),
                "post-render {} scan should report the unexpected generated zero-width character",
                format.extension()
            );
        }
        if std::process::Command::new("lualatex")
            .arg("--version")
            .output()
            .is_ok()
            && std::process::Command::new("pdftotext")
                .arg("-v")
                .output()
                .is_ok()
        {
            let pdf = app
                .compile_artifact(story_document::CompileFormat::Pdf, false)
                .unwrap();
            assert!(
                !pdf.diagnostics.iter().any(|diagnostic| {
                    diagnostic.code == "generated-text-validation-unavailable"
                }),
                "PDF output should be inspected when the local extractor is available"
            );
        }
        assert_eq!(app.load_scene_text(scene).unwrap().0, "A\u{200b}B");
    }

    #[test]
    fn excluded_scenes_remain_editable_but_are_absent_from_default_compile() {
        let directory = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let included = app.create_scene(chapter, "Included", 0).unwrap();
        let excluded = app.create_scene(chapter, "Set Aside", 1).unwrap();
        for (scene, text) in [
            (included, "This stays in the book."),
            (excluded, "This draft is set aside."),
        ] {
            let (_, hash) = app.load_scene_text(scene).unwrap();
            app.save_scene_text(scene, Some(&hash), text).unwrap();
        }

        app.set_scene_included(excluded, false).unwrap();
        assert!(!app.scene_is_included(excluded).unwrap());
        assert_eq!(
            app.load_scene_text(excluded).unwrap().0,
            "This draft is set aside."
        );
        let compiled = app
            .compile_artifact(story_document::CompileFormat::Markdown, false)
            .unwrap();
        let compiled = String::from_utf8(compiled.bytes).unwrap();
        assert!(compiled.contains("This stays in the book."));
        assert!(!compiled.contains("This draft is set aside."));

        app.set_scene_included(excluded, true).unwrap();
        let compiled = app
            .compile_artifact(story_document::CompileFormat::Markdown, false)
            .unwrap();
        assert!(
            String::from_utf8(compiled.bytes)
                .unwrap()
                .contains("This draft is set aside.")
        );
    }

    #[test]
    fn excluded_chapter_prose_is_retained_but_omitted_from_default_compile() {
        let directory = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
        let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
        let body = app
            .create_content_unit(
                ContentUnitKind::ChapterBody,
                "Chapter One",
                Some(chapter),
                0,
                None,
            )
            .unwrap();
        let (_, hash) = app.load_content_unit_text(body).unwrap();
        app.save_content_unit_text(body, Some(&hash), "Private introduction remains editable.")
            .unwrap();

        app.set_content_unit_included(body, false).unwrap();
        assert!(!app.get_content_unit(body).unwrap().included);
        assert_eq!(
            app.load_content_unit_text(body).unwrap().0,
            "Private introduction remains editable."
        );
        let compiled = app
            .compile_artifact(story_document::CompileFormat::Markdown, false)
            .unwrap();
        assert!(
            !String::from_utf8(compiled.bytes)
                .unwrap()
                .contains("Private introduction remains editable.")
        );

        let assembly = app.create_assembly("Selected draft excerpt").unwrap();
        app.add_assembly_content_unit(assembly, body, 0).unwrap();
        assert!(
            app.compile_assembly_markdown(assembly)
                .unwrap()
                .contains("Private introduction remains editable.")
        );

        app.set_content_unit_included(body, true).unwrap();
        let compiled = app
            .compile_artifact(story_document::CompileFormat::Markdown, false)
            .unwrap();
        assert!(
            String::from_utf8(compiled.bytes)
                .unwrap()
                .contains("Private introduction remains editable.")
        );
    }

    #[test]
    fn unplaced_scene_is_persistent_but_omitted_until_explicitly_placed() {
        let directory = tempfile::tempdir().unwrap();
        let project = directory.path().join("Novel");
        let mut app = WriterApp::create_project(&project, "Novel").unwrap();
        let scene = app.create_unplaced_scene("Unplaced idea").unwrap();
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), "Drafted before choosing a chapter.")
            .unwrap();
        assert_eq!(app.get_scene(scene).unwrap().chapter_id, None);

        let compiled = app
            .compile_artifact(story_document::CompileFormat::Markdown, false)
            .unwrap();
        assert!(
            !String::from_utf8(compiled.bytes)
                .unwrap()
                .contains("Drafted before choosing a chapter.")
        );

        let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
        app.move_scene(scene, chapter, 0).unwrap();
        let compiled = app
            .compile_artifact(story_document::CompileFormat::Markdown, false)
            .unwrap();
        assert!(
            String::from_utf8(compiled.bytes)
                .unwrap()
                .contains("Drafted before choosing a chapter.")
        );
        drop(app);

        let reopened = WriterApp::open_project(project).unwrap();
        let record = reopened.get_scene(scene).unwrap();
        assert_eq!(record.scene.title, "Unplaced idea");
        assert_eq!(record.chapter_id, Some(chapter));
        assert_eq!(
            reopened.load_scene_text(scene).unwrap().0,
            "Drafted before choosing a chapter."
        );
    }

    #[test]
    fn failed_one_off_renderer_attempt_is_recorded_without_an_artifact() {
        let dir = tempfile::tempdir().unwrap();
        let app = WriterApp::create_project(dir.path().join("Novel"), "A Novel").unwrap();
        let result = app.render_artifact_recording_failure(
            "One-off Compile",
            story_document::CompileFormat::Epub,
            || Err(AppError::Domain("synthetic renderer failure".into())),
        );
        assert!(
            matches!(result, Err(AppError::Domain(message)) if message == "synthetic renderer failure")
        );

        let runs = app.list_compile_results().unwrap();
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].configuration, "One-off Compile");
        assert_eq!(runs[0].format.as_deref(), Some("EPUB"));
        assert!(!runs[0].succeeded);
        assert!(runs[0].outputs.is_empty());
        assert!(uuid::Uuid::parse_str(&runs[0].run_id).is_ok());
        assert_eq!(
            runs[0].error.as_deref(),
            Some("invalid domain input: synthetic renderer failure")
        );
        assert!(runs[0].source_fingerprint.is_some());
    }

    #[test]
    fn named_compile_configuration_tracks_only_managed_outputs_and_preserves_sources() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("Compile project");
        let mut app = WriterApp::create_project(&project, "Compile project").unwrap();
        let chapter = app.create_chapter(None, "Opening", 0).unwrap();
        let scene = app.create_scene(chapter, "First scene", 0).unwrap();
        let (_, source_hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(
            scene,
            Some(&source_hash),
            "Canonical prose remains here. TODO",
        )
        .unwrap();
        let (_, expected_hash) = app.load_scene_text(scene).unwrap();
        let recipe = story_document::EditionRecipe {
            version: 1,
            name: "Plain Manuscript".into(),
            format: story_document::CompileFormat::Markdown,
            assembly_id: None,
            output: "exports/compile/plain/manuscript.md".into(),
            metadata_title: None,
            metadata_author: None,
            cover_image: None,
            design: story_document::BookDesign::Manuscript,
            expand_transclusions: false,
            spellcheck: false,
            language: None,
            dictionary: None,
            spelling_engine: story_document::SpellcheckEngine::default(),
            diagnostics: story_document::DiagnosticPolicy::default(),
            presentation: story_document::CompilePresentation::default(),
        };
        app.create_compile_configuration("plain", &recipe).unwrap();
        assert!(app.create_compile_configuration("plain", &recipe).is_err());
        assert_eq!(app.list_compile_configurations().unwrap(), vec!["plain"]);

        let output = project.join(&recipe.output);
        fs::create_dir_all(output.parent().unwrap()).unwrap();
        fs::write(output.parent().unwrap().join("author-note.txt"), "keep me").unwrap();
        fs::write(&output, "unmanaged content").unwrap();
        assert!(app.compile_configuration("plain", false).is_err());
        assert_eq!(fs::read_to_string(&output).unwrap(), "unmanaged content");
        let failed = app.list_compile_results().unwrap();
        assert_eq!(failed.len(), 1);
        assert!(!failed[0].succeeded);
        assert_eq!(failed[0].format.as_deref(), Some("MD"));
        assert!(
            failed[0]
                .error
                .as_deref()
                .is_some_and(|message| message.contains("not managed"))
        );

        fs::remove_file(&output).unwrap();
        let result = app.compile_configuration("plain", false).unwrap();
        assert_eq!(result.configuration, "plain");
        assert!(result.outputs.contains(&recipe.output));
        assert!(output.exists());
        assert!(Path::new(&format!("{}.source-map.json", output.display())).exists());
        assert!(app.compile_configuration("plain", false).is_ok());
        assert!(app.list_compile_results().unwrap().iter().any(|record| {
            record.succeeded
                && record.outputs.contains(&recipe.output)
                && record.version == 6
                && record.format.as_deref() == Some("MD")
                && record.diagnostics.iter().any(|item| {
                    item.code == "PUB004"
                        && item.source_entity_id.as_deref() == Some(&scene.to_string())
                })
        }));
        assert!(
            app.list_compile_results()
                .unwrap()
                .iter()
                .all(|record| !record.stale)
        );
        let (compiled_text, compiled_hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&compiled_hash), "Changed after compile.")
            .unwrap();
        assert!(
            app.list_compile_results()
                .unwrap()
                .iter()
                .all(|record| record.stale)
        );
        let (_, changed_hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&changed_hash), &compiled_text)
            .unwrap();
        assert!(
            app.list_compile_results()
                .unwrap()
                .iter()
                .all(|record| !record.stale)
        );

        fs::write(&output, "author edited generated output").unwrap();
        assert!(app.clean_compile_configuration("plain").is_err());
        assert_eq!(
            fs::read_to_string(&output).unwrap(),
            "author edited generated output"
        );
        assert!(app.compile_configuration("plain", false).is_err());
        app.compile_configuration("plain", true).unwrap();

        let cleaned = app.clean_compile_configuration("plain").unwrap();
        assert!(cleaned.contains(&recipe.output));
        assert!(!output.exists());
        assert!(output.parent().unwrap().join("author-note.txt").exists());
        let (source, actual_hash) = app.load_scene_text(scene).unwrap();
        assert_eq!(source, "Canonical prose remains here. TODO");
        assert_eq!(actual_hash, expected_hash);
    }

    #[test]
    fn compile_configuration_applies_presentation_rules_without_mutating_manuscript() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("Novel");
        let mut app = WriterApp::create_project(&project, "Novel").unwrap();
        let section = app.create_section("Internal container", 0).unwrap();
        let first_chapter = app.create_chapter(Some(section), "...", 0).unwrap();
        let second_chapter = app.create_chapter(Some(section), "...", 1).unwrap();
        let first_scene = app.create_scene(first_chapter, "Event 1", 0).unwrap();
        let second_scene = app.create_scene(first_chapter, "Event 2", 1).unwrap();
        let third_scene = app.create_scene(second_chapter, "Event 3", 0).unwrap();
        for (scene, text) in [
            (first_scene, "The first paragraph."),
            (second_scene, "The second paragraph."),
            (third_scene, "The final paragraph."),
        ] {
            let (_, hash) = app.load_scene_text(scene).unwrap();
            app.save_scene_text(scene, Some(&hash), text).unwrap();
        }
        let source_before = app.load_scene_text(first_scene).unwrap();
        let presentation = story_document::CompilePresentation {
            include_section_titles: false,
            include_scene_titles: false,
            chapter_title_template: Some("Chapter {number}".into()),
            scene_separator: Some("* * *".into()),
            ..story_document::CompilePresentation::default()
        };
        let recipe = story_document::EditionRecipe {
            version: 1,
            name: "Retail E-book".into(),
            format: story_document::CompileFormat::Markdown,
            assembly_id: None,
            output: "exports/compile/retail/manuscript.md".into(),
            metadata_title: None,
            metadata_author: None,
            cover_image: None,
            design: story_document::BookDesign::Manuscript,
            expand_transclusions: false,
            spellcheck: false,
            language: None,
            dictionary: None,
            spelling_engine: story_document::SpellcheckEngine::default(),
            diagnostics: story_document::DiagnosticPolicy::default(),
            presentation,
        };
        app.create_compile_configuration("retail", &recipe).unwrap();
        app.compile_configuration("retail", false).unwrap();
        let output = fs::read_to_string(project.join(&recipe.output)).unwrap();
        assert!(!output.contains("Internal container"));
        assert!(!output.contains("Event 1"));
        assert!(!output.contains("..."));
        assert!(
            output
                .contains("## Chapter 1\n\nThe first paragraph.\n\n* * *\n\nThe second paragraph.")
        );
        assert!(output.contains("## Chapter 2\n\nThe final paragraph."));
        assert!(!output.contains("Chapter 3"));
        assert_eq!(app.load_scene_text(first_scene).unwrap(), source_before);
    }

    #[test]
    fn publication_profile_inclusion_overrides_are_independent_of_manuscript_state() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("Novel");
        let mut app = WriterApp::create_project(&project, "Novel").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let included_by_profile = app.create_scene(chapter, "Profile-only", 0).unwrap();
        let excluded_by_profile = app.create_scene(chapter, "Manuscript-only", 1).unwrap();
        for (scene, text) in [
            (
                included_by_profile,
                "This appears only in the alternate edition.",
            ),
            (
                excluded_by_profile,
                "This appears only in the canonical manuscript.",
            ),
        ] {
            let (_, hash) = app.load_scene_text(scene).unwrap();
            app.save_scene_text(scene, Some(&hash), text).unwrap();
        }
        app.set_scene_included(included_by_profile, false).unwrap();
        let mut presentation = story_document::CompilePresentation::default();
        presentation
            .item_inclusion_overrides
            .insert(format!("group:{chapter}"), false);
        presentation
            .item_inclusion_overrides
            .insert(format!("unit:{included_by_profile}"), true);
        let recipe = story_document::EditionRecipe {
            version: 1,
            name: "Alternate edition".into(),
            format: story_document::CompileFormat::Markdown,
            assembly_id: None,
            output: "exports/alternate.md".into(),
            metadata_title: None,
            metadata_author: None,
            cover_image: None,
            design: story_document::BookDesign::Manuscript,
            expand_transclusions: false,
            spellcheck: false,
            language: None,
            dictionary: None,
            spelling_engine: story_document::SpellcheckEngine::default(),
            diagnostics: story_document::DiagnosticPolicy::default(),
            presentation,
        };

        let artifact = app.compile_artifact_for_edition(&recipe).unwrap();
        let output = String::from_utf8(artifact.bytes).unwrap();
        assert!(output.contains("alternate edition"));
        assert!(!output.contains("canonical manuscript"));
        assert!(!app.store.scene_is_included(included_by_profile).unwrap());
        assert!(app.store.scene_is_included(excluded_by_profile).unwrap());
    }

    #[test]
    fn compile_diagnostics_include_revision_mapped_proofreading_and_werror_blocks_output() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("Novel");
        let mut app = WriterApp::create_project(&project, "Novel").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let scene = app.create_scene(chapter, "Opening", 0).unwrap();
        let (_, original_hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&original_hash), "Mara said said.")
            .unwrap();

        let diagnostics = app.compile_diagnostics().unwrap();
        let repeated = diagnostics
            .iter()
            .find(|item| item.code == "repeated-word")
            .unwrap();
        assert_eq!(repeated.category, "mechanical-proofreading");
        assert_eq!(
            repeated.source_entity_id.as_deref(),
            Some(scene.to_string().as_str())
        );
        let range = repeated.source_range.as_ref().unwrap();
        assert_eq!("Mara said said.".get(range.start..range.end), Some("said"));
        assert_eq!(
            repeated.severity,
            story_document::DiagnosticSeverity::Warning
        );

        app.create_builtin_compile_configuration("strict", "plain")
            .unwrap();
        let config_path = project.join(".writers-ide/compile-configurations/strict.toml");
        let mut recipe = story_document::EditionRecipe::from_toml(
            &std::fs::read_to_string(&config_path).unwrap(),
        )
        .unwrap();
        recipe.diagnostics.warnings_as_errors = true;
        std::fs::write(&config_path, recipe.to_toml().unwrap()).unwrap();
        let failed = app.compile_configuration("strict", false).unwrap();
        assert_eq!(failed.status, "failed");
        assert!(failed.outputs.is_empty());
        let repeated = failed
            .diagnostics
            .iter()
            .find(|item| item.code == "repeated-word")
            .unwrap();
        assert_eq!(
            repeated.severity,
            story_document::DiagnosticSeverity::Warning
        );
        assert_eq!(
            repeated.effective_level,
            Some(story_document::DiagnosticLevel::Error)
        );
        assert!(
            !project
                .join("exports/compile/strict/manuscript.txt")
                .exists()
        );

        app.create_builtin_compile_configuration("quiet", "plain")
            .unwrap();
        let config_path = project.join(".writers-ide/compile-configurations/quiet.toml");
        let mut recipe = story_document::EditionRecipe::from_toml(
            &std::fs::read_to_string(&config_path).unwrap(),
        )
        .unwrap();
        recipe.diagnostics.preset = story_document::DiagnosticPreset::Quiet;
        std::fs::write(config_path, recipe.to_toml().unwrap()).unwrap();
        let quiet = app.compile_configuration("quiet", false).unwrap();
        assert_eq!(quiet.status, "success");
        assert!(quiet.diagnostics.is_empty());
    }

    #[test]
    fn compile_diagnostics_warn_when_a_story_cross_reference_target_is_excluded() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(dir.path().join("Novel"), "Novel").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let source = app.create_scene(chapter, "Source", 0).unwrap();
        let target = app.create_scene(chapter, "Destination", 1).unwrap();
        app.create_story_link(&story_core::StoryLink {
            id: story_core::LinkId::new(),
            source: story_core::EntityRef::Scene(source),
            source_anchor: None,
            target: story_core::EntityRef::Scene(target),
            target_anchor: None,
            kind: story_core::LinkKind::Navigates,
            label: "Return to the first signal".into(),
        })
        .unwrap();
        app.set_scene_included(target, false).unwrap();

        let diagnostics = app.compile_diagnostics().unwrap();
        let diagnostic = diagnostics
            .iter()
            .find(|item| item.code == "xref-target-excluded")
            .expect("Compile Diagnostics should identify a cross-reference omitted by inclusion");
        assert_eq!(
            diagnostic.source_entity_id.as_deref(),
            Some(source.to_string().as_str())
        );
        assert!(diagnostic.message.contains("Return to the first signal"));
        assert!(
            diagnostic
                .remediation_hint
                .as_deref()
                .unwrap()
                .contains("Include")
        );
    }

    #[test]
    fn compile_diagnostics_identify_index_marks_omitted_with_an_excluded_scene() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(dir.path().join("Novel"), "Novel").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let scene = app.create_scene(chapter, "Map Room", 0).unwrap();
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), "Maps fill the table.")
            .unwrap();
        app.create_semantic_index_entry(
            scene, 0, 4, "Maps", "", "", "Maps", None, None, None, None,
        )
        .unwrap();
        let ir = story_pipeline::compile_ir(&app.processing_input().unwrap());
        assert_eq!(ir.index_entries[0].start_byte, 0);
        app.set_scene_included(scene, false).unwrap();

        let diagnostics = app.compile_diagnostics().unwrap();
        let warning = diagnostics
            .iter()
            .find(|item| item.code == "index-entry-source-unavailable")
            .expect("the omitted mark must be reported before the generated index drops it");
        assert!(warning.message.contains("Maps"));
        assert!(warning.message.contains("not in this publication"));
        assert_eq!(
            warning.source_entity_id.as_deref(),
            Some(scene.to_string().as_str())
        );
        assert!(
            warning
                .remediation_hint
                .as_deref()
                .unwrap()
                .contains("Include")
        );
    }

    #[test]
    fn compile_diagnostics_report_stale_index_anchors_without_publishing_them() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(dir.path().join("Novel"), "Novel").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let scene = app.create_scene(chapter, "Map Room", 0).unwrap();
        let (_, initial_hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&initial_hash), "The old passage is here.")
            .unwrap();
        app.create_semantic_index_entry(
            scene,
            4,
            7,
            "old",
            "The ",
            " passage is",
            "Old clue",
            None,
            None,
            None,
            None,
        )
        .unwrap();
        let (_, marked_hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(
            scene,
            Some(&marked_hash),
            "The replacement passage is here.",
        )
        .unwrap();

        let marks = app.list_semantic_index_entries().unwrap();
        assert_eq!(marks.len(), 1);
        assert_ne!(marks[0].anchor_state, "current");
        let ir = story_pipeline::compile_ir(&app.processing_input().unwrap());
        assert_eq!(
            ir.index_entries.len(),
            1,
            "retain the stale mark for diagnostics"
        );
        assert!(ir.index_entries[0].stale);
        let diagnostic = app
            .compile_diagnostics()
            .unwrap()
            .into_iter()
            .find(|item| item.code == "index-entry-anchor-stale")
            .expect("Compile Diagnostics should disclose an invalidated passage mark");
        assert!(diagnostic.message.contains("Old clue"));
        assert_eq!(
            diagnostic.source_entity_id.as_deref(),
            Some(scene.to_string().as_str())
        );

        let compiled = String::from_utf8(
            app.compile_artifact(story_document::CompileFormat::Markdown, false)
                .unwrap()
                .bytes,
        )
        .unwrap();
        assert!(compiled.contains("The replacement passage is here."));
        assert!(!compiled.contains("# Index"), "{compiled}");
        assert!(!compiled.contains("Old clue"), "{compiled}");
    }

    #[test]
    fn compile_time_grammar_is_opt_in_language_aware_and_source_mapped() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("Novel");
        let mut app = WriterApp::create_project(&project, "Novel").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let scene = app.create_scene(chapter, "Opening", 0).unwrap();
        let (_, hash) = app.load_scene_text(scene).unwrap();
        let source = "They is ready.";
        app.save_scene_text(scene, Some(&hash), source).unwrap();

        assert!(
            app.compile_diagnostics()
                .unwrap()
                .iter()
                .all(|item| item.category != "grammar")
        );

        let mut config = app.proofreading_config().unwrap();
        config.grammar.compile_enabled = true;
        app.save_proofreading_config(&config).unwrap();
        let diagnostics = app.compile_diagnostics().unwrap();
        let grammar = diagnostics
            .iter()
            .find(|item| item.category == "grammar")
            .expect("enabled compile grammar pass reports the sentence error");
        assert_eq!(
            grammar.source_entity_id.as_deref(),
            Some(scene.to_string().as_str())
        );
        let range = grammar.source_range.as_ref().unwrap();
        assert!(source.is_char_boundary(range.start));
        assert!(source.is_char_boundary(range.end));
        assert_eq!(source.get(range.start..range.end).unwrap(), "is");

        app.set_project_language("fr-FR").unwrap();
        let diagnostics = app.compile_diagnostics().unwrap();
        assert!(diagnostics.iter().any(|item| {
            item.code == "grammar-language-unsupported"
                && item.message.contains("fr-FR")
                && item.message.contains("spelling checks remain available")
        }));
    }

    #[test]
    fn finding_suppressions_are_audited_expiring_and_revalidated_against_current_findings() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("Suppressions");
        let mut app = WriterApp::create_project(&project, "Suppressions").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let scene = app.create_scene(chapter, "Opening", 0).unwrap();
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), "TODO: resolve this clue.")
            .unwrap();
        let finding = app
            .compile_diagnostics()
            .unwrap()
            .into_iter()
            .find(|diagnostic| diagnostic.code == "PUB004")
            .unwrap();
        let id = app
            .add_diagnostic_suppression(
                &finding,
                "finding",
                "Intentional placeholder during draft",
                None,
            )
            .unwrap();
        let current = app.compile_diagnostics().unwrap();
        let finding = current.iter().find(|item| item.code == "PUB004").unwrap();
        assert!(finding.suppressed);
        assert_eq!(finding.suppressed_by.as_deref(), Some(id.as_str()));
        let record = app.diagnostic_suppressions().unwrap().remove(0);
        assert_eq!(record.status, "active");
        assert_eq!(record.reason, "Intentional placeholder during draft");
        assert!(record.triggering_fingerprint.is_some());
        app.create_builtin_compile_configuration("strict", "plain")
            .unwrap();
        let config_path = project.join(".writers-ide/compile-configurations/strict.toml");
        let mut recipe =
            story_document::EditionRecipe::from_toml(&fs::read_to_string(&config_path).unwrap())
                .unwrap();
        recipe.diagnostics.warnings_as_errors = true;
        fs::write(&config_path, recipe.to_toml().unwrap()).unwrap();
        let build = app.compile_configuration("strict", false).unwrap();
        assert_eq!(build.status, "success");
        let logged_finding = build
            .diagnostics
            .iter()
            .find(|item| item.code == "PUB004")
            .unwrap();
        assert!(logged_finding.suppressed);
        assert_eq!(
            logged_finding.effective_level,
            Some(story_document::DiagnosticLevel::Error)
        );

        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), "The clue remains unresolved.")
            .unwrap();
        assert!(
            app.compile_diagnostics()
                .unwrap()
                .iter()
                .all(|item| item.code != "PUB004")
        );
        assert_eq!(app.diagnostic_suppressions().unwrap()[0].status, "stale");

        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), "TODO: resolve this clue.")
            .unwrap();
        let restored = app
            .compile_diagnostics()
            .unwrap()
            .into_iter()
            .find(|item| item.code == "PUB004")
            .unwrap();
        assert!(restored.suppressed);
        assert_eq!(app.diagnostic_suppressions().unwrap()[0].status, "active");
        drop(app);
        let reopened = WriterApp::open_project(&project).unwrap();
        assert_eq!(reopened.diagnostic_suppressions().unwrap()[0].id, id);
    }

    #[test]
    fn compile_preflight_reports_navigable_unicode_findings_with_document_language() {
        let directory = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
        app.set_project_language("en-GB").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let english = app.create_scene(chapter, "English", 0).unwrap();
        let (_, hash) = app.load_scene_text(english).unwrap();
        app.save_scene_text(english, Some(&hash), "A\u{00A0}word with\u{200B}spacing.")
            .unwrap();
        let french = app.create_scene(chapter, "French", 1).unwrap();
        app.set_scene_language(french, Some("fr-FR")).unwrap();
        let (_, hash) = app.load_scene_text(french).unwrap();
        app.save_scene_text(
            french,
            Some(&hash),
            "«\u{00A0}bonjour\u{202F}; texte\u{202F}! »",
        )
        .unwrap();
        let excluded = app.create_scene(chapter, "Excluded", 2).unwrap();
        let (_, hash) = app.load_scene_text(excluded).unwrap();
        app.save_scene_text(excluded, Some(&hash), "Private\u{00A0}material.")
            .unwrap();
        app.set_scene_included(excluded, false).unwrap();

        let diagnostics = app.compile_diagnostics().unwrap();
        let unicode = diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.category == "unicode-hygiene")
            .collect::<Vec<_>>();
        assert_eq!(unicode.len(), 2);
        let nbsp = unicode
            .iter()
            .find(|diagnostic| diagnostic.code == "unicode-u00a0")
            .unwrap();
        assert_eq!(
            nbsp.source_entity_id.as_deref(),
            Some(english.to_string().as_str())
        );
        assert_eq!(nbsp.severity, story_document::DiagnosticSeverity::Warning);
        assert_eq!(
            nbsp.source_range,
            Some(story_document::SourceRange { start: 1, end: 3 })
        );
        assert!(unicode.iter().any(|diagnostic| {
            diagnostic.code == "unicode-u200b"
                && diagnostic.source_entity_id.as_deref() == Some(english.to_string().as_str())
        }));
        assert!(!unicode.iter().any(|diagnostic| {
            diagnostic.source_entity_id.as_deref() == Some(french.to_string().as_str())
        }));
        assert_eq!(
            app.load_scene_text(english).unwrap().0,
            "A\u{00A0}word with\u{200B}spacing."
        );
        assert_eq!(
            app.load_scene_text(french).unwrap().0,
            "«\u{00A0}bonjour\u{202F}; texte\u{202F}! »"
        );

        let recipe = story_document::EditionRecipe {
            version: 1,
            name: "Unicode Check".into(),
            format: story_document::CompileFormat::Markdown,
            assembly_id: None,
            output: "exports/compile/unicode/manuscript.md".into(),
            metadata_title: None,
            metadata_author: None,
            cover_image: None,
            design: story_document::BookDesign::Manuscript,
            expand_transclusions: false,
            spellcheck: false,
            language: None,
            dictionary: None,
            spelling_engine: story_document::SpellcheckEngine::default(),
            diagnostics: story_document::DiagnosticPolicy::default(),
            presentation: story_document::CompilePresentation::default(),
        };
        app.create_compile_configuration("unicode", &recipe)
            .unwrap();
        let build = app.compile_configuration("unicode", false).unwrap();
        assert_eq!(build.status, "success");
        assert!(build.diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "unicode-u00a0"
                && diagnostic.effective_level == Some(story_document::DiagnosticLevel::Warning)
        }));
        let output =
            fs::read_to_string(directory.path().join("Novel").join(&recipe.output)).unwrap();
        assert!(output.contains('\u{00A0}'));
        assert!(!output.contains("Private"));

        let mut strict = recipe.clone();
        strict.name = "Strict Unicode Check".into();
        strict.output = "exports/compile/unicode-strict/manuscript.md".into();
        strict.diagnostics.warnings_as_errors = true;
        app.create_compile_configuration("unicode-strict", &strict)
            .unwrap();
        let blocked = app.compile_configuration("unicode-strict", false).unwrap();
        assert_eq!(blocked.status, "failed");
        assert!(blocked.outputs.is_empty());
        assert!(blocked.diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "unicode-u00a0"
                && diagnostic.effective_level == Some(story_document::DiagnosticLevel::Error)
        }));
        assert!(!directory.path().join("Novel").join(&strict.output).exists());
    }

    #[test]
    fn compile_diagnostics_add_thresholded_plot_gaps_and_gate_timeline_checks_by_preference() {
        let directory = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let first = app.create_scene(chapter, "First", 0).unwrap();
        let middle = app.create_scene(chapter, "Middle", 1).unwrap();
        let last = app.create_scene(chapter, "Last", 2).unwrap();
        let character = app.create_character("Mara").unwrap();
        app.link_character(first, character, ParticipationRole::Major)
            .unwrap();
        app.link_character(last, character, ParticipationRole::Major)
            .unwrap();
        app.update_scene_story_interval(
            first,
            StoryInterval::closed(StoryTime::exact(0), StoryTime::exact(100)),
        )
        .unwrap();
        app.update_scene_story_interval(
            last,
            StoryInterval::closed(StoryTime::exact(50), StoryTime::exact(75)),
        )
        .unwrap();
        let plotline = app.create_plotline("The Compass").unwrap();
        for scene in [first, last] {
            app.set_scene_plotlines(
                scene,
                &[ScenePlotline {
                    plotline_id: plotline,
                    role: "advances".into(),
                    share_basis_points: None,
                }],
                WordAttributionPolicy::Overlap,
            )
            .unwrap();
        }
        assert_eq!(app.get_scene(middle).unwrap().scene.title, "Middle");

        let policy = story_document::DiagnosticPolicy {
            minimum_plotline_gap_scenes: Some(1),
            ..story_document::DiagnosticPolicy::default()
        };
        let disabled = app.compile_diagnostics_with_policy(&policy).unwrap();
        assert!(disabled.iter().any(|finding| finding.code == "PLOT001"));
        assert!(!disabled.iter().any(|finding| finding.code == "CHR001"));

        app.set_chronology_preferences(ChronologyPreferences {
            enabled: true,
            ..ChronologyPreferences::default()
        })
        .unwrap();
        let bridge = app.create_location("Bridge").unwrap();
        let vault = app.create_location("Vault").unwrap();
        for (scene_id, location) in [(first, bridge), (last, vault)] {
            let mut scene = app.get_scene(scene_id).unwrap().scene;
            scene.start_location = Some(location);
            app.update_scene_metadata(&scene).unwrap();
        }
        app.add_location_incompatibility_rule(&LocationIncompatibilityRule {
            id: ContinuityRuleId::new(),
            first_location: bridge,
            second_location: vault,
            description: "Mara cannot be in both places".into(),
            enabled: true,
        })
        .unwrap();
        let predecessor = EventId::new();
        let successor = EventId::new();
        app.add_story_event(&StoryEvent {
            id: predecessor,
            title: "Arrival".into(),
            description: String::new(),
            start: StoryTime::exact(80),
            end: StoryTime::exact(90),
            source_time_text: "later".into(),
        })
        .unwrap();
        app.add_story_event(&StoryEvent {
            id: successor,
            title: "Departure".into(),
            description: String::new(),
            start: StoryTime::exact(10),
            end: StoryTime::exact(20),
            source_time_text: "earlier".into(),
        })
        .unwrap();
        app.link_event(first, predecessor, "depicts").unwrap();
        app.link_event(last, successor, "depicts").unwrap();
        app.add_event_dependency(&StoryEventDependency {
            predecessor,
            successor,
            kind: "precedes".into(),
            notes: "Arrival must precede departure".into(),
        })
        .unwrap();
        let enabled = app.compile_diagnostics_with_policy(&policy).unwrap();
        let overlap = enabled
            .iter()
            .find(|finding| finding.code == "CHR001")
            .unwrap();
        assert_eq!(
            overlap.source_entity_id.as_deref(),
            Some(first.to_string().as_str())
        );
        assert_eq!(
            overlap.severity,
            story_document::DiagnosticSeverity::Warning
        );
        assert!(enabled.iter().any(|finding| finding.code == "PLOT001"));
        assert!(enabled.iter().any(|finding| finding.code == "LOC001"));
        assert!(enabled.iter().any(|finding| finding.code == "EVT001"));
        let extended = app
            .compile_diagnostics_with_policy(&story_document::DiagnosticPolicy {
                preset: story_document::DiagnosticPreset::Extended,
                ..story_document::DiagnosticPolicy::default()
            })
            .unwrap();
        assert!(!extended.iter().any(|finding| finding.code == "PLOT001"));
        let pedantic = app
            .compile_diagnostics_with_policy(&story_document::DiagnosticPolicy {
                preset: story_document::DiagnosticPreset::Pedantic,
                ..story_document::DiagnosticPolicy::default()
            })
            .unwrap();
        assert!(pedantic.iter().any(|finding| finding.code == "PLOT001"));
    }

    #[test]
    fn diagnostic_suppression_rejects_operational_errors_and_expires_without_hiding_a_finding() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(dir.path().join("Expiry"), "Expiry").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let scene = app.create_scene(chapter, "Opening", 0).unwrap();
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), "TODO: review.")
            .unwrap();
        let finding = app
            .compile_diagnostics()
            .unwrap()
            .into_iter()
            .find(|diagnostic| diagnostic.code == "PUB004")
            .unwrap();
        let expiry = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64
            + 5_000;
        app.add_diagnostic_suppression(&finding, "rule", "Temporary review", Some(expiry))
            .unwrap();
        std::thread::sleep(std::time::Duration::from_millis(5_010));
        let current = app
            .compile_diagnostics()
            .unwrap()
            .into_iter()
            .find(|item| item.code == "PUB004")
            .unwrap();
        assert!(!current.suppressed);
        assert_eq!(app.diagnostic_suppressions().unwrap()[0].status, "expired");

        let renderer_error = story_document::CompileDiagnostic {
            code: "TEX_FATAL".into(),
            category: "renderer".into(),
            severity: story_document::DiagnosticSeverity::Error,
            effective_level: Some(story_document::DiagnosticLevel::Error),
            message: "renderer failed".into(),
            remediation_hint: None,
            source_entity_id: None,
            source_range: None,
            generated_file: None,
            generated_line: None,
            suppressed_by: None,
            suppressed: false,
        };
        assert!(
            app.add_diagnostic_suppression(&renderer_error, "rule", "hide fatal", None)
                .is_err()
        );
    }

    #[test]
    fn compile_configuration_paths_cannot_escape_managed_output_or_follow_symlinks() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("Novel");
        let app = WriterApp::create_project(&project, "Novel").unwrap();
        let mut recipe = story_document::EditionRecipe {
            version: 1,
            name: "Unsafe".into(),
            format: story_document::CompileFormat::Markdown,
            assembly_id: None,
            output: "exports/compile/unsafe/../../manuscript/scene.md".into(),
            metadata_title: None,
            metadata_author: None,
            cover_image: None,
            design: story_document::BookDesign::default(),
            expand_transclusions: false,
            spellcheck: false,
            language: None,
            dictionary: None,
            spelling_engine: story_document::SpellcheckEngine::default(),
            diagnostics: story_document::DiagnosticPolicy::default(),
            presentation: story_document::CompilePresentation::default(),
        };
        assert!(app.create_compile_configuration("unsafe", &recipe).is_err());

        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            let outside = dir.path().join("outside");
            fs::create_dir(&outside).unwrap();
            let config_project = dir.path().join("Config symlink");
            let config_app = WriterApp::create_project(&config_project, "Config symlink").unwrap();
            symlink(
                &outside,
                config_project.join(".writers-ide/compile-configurations"),
            )
            .unwrap();
            let safe_recipe = story_document::EditionRecipe {
                output: "exports/compile/unsafe/manuscript.md".into(),
                ..recipe.clone()
            };
            assert!(
                config_app
                    .create_compile_configuration("unsafe", &safe_recipe)
                    .is_err()
            );
            assert!(fs::read_dir(&outside).unwrap().next().is_none());

            let exports = project.join("exports");
            fs::create_dir_all(&exports).unwrap();
            symlink(&outside, exports.join("compile")).unwrap();
            recipe.output = "exports/compile/unsafe/manuscript.md".into();
            app.create_compile_configuration("unsafe", &recipe).unwrap();
            assert!(app.compile_configuration("unsafe", false).is_err());
            assert!(fs::read_dir(&outside).unwrap().next().is_none());
        }
    }

    #[test]
    fn splitting_a_scene_preserves_formatted_passages_order_metadata_and_snapshot() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("Novel");
        let mut app = WriterApp::create_project(&project, "Novel").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let scene = app.create_scene(chapter, "Opening", 0).unwrap();
        let source = "First **bold** passage.\n\nSelected title and the second _scene_ passage.";
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), source).unwrap();
        let mut metadata = app.get_scene_metadata(scene).unwrap();
        metadata.synopsis = "The shared planning context".into();
        metadata.target_words = Some(1200);
        app.update_scene_metadata(&metadata).unwrap();
        let (source, expected_hash) = app.load_scene_text(scene).unwrap();
        let selected = "Selected title";
        let selected_start = source.find(selected).unwrap();
        let selected_end = selected_start + selected.len();
        let prefix = &source[..selected_start];
        let suffix = &source[selected_end..];

        let (created, prefix_hash, suffix_hash) = app
            .split_scene_document(
                scene,
                &expected_hash,
                selected_end,
                selected,
                prefix,
                suffix,
            )
            .unwrap();

        assert_eq!(
            app.load_scene_text(scene).unwrap(),
            (prefix.into(), prefix_hash)
        );
        assert_eq!(
            app.load_scene_text(created).unwrap(),
            (suffix.into(), suffix_hash)
        );
        let created_metadata = app.get_scene_metadata(created).unwrap();
        assert_eq!(created_metadata.title, selected);
        assert_eq!(created_metadata.synopsis, "The shared planning context");
        let source_metadata = app.get_scene_metadata(scene).unwrap();
        let policy = app.effective_scene_word_count_policy(scene).unwrap();
        let prefix_words = u64::from(story_core::count_words_with_policy(prefix, policy));
        let suffix_words = u64::from(story_core::count_words_with_policy(suffix, policy));
        let expected_source_target = 1200 * prefix_words / (prefix_words + suffix_words);
        assert_eq!(source_metadata.target_words, Some(expected_source_target));
        assert_eq!(
            created_metadata.target_words,
            Some(1200 - expected_source_target)
        );
        assert_eq!(
            source_metadata.target_words.unwrap() + created_metadata.target_words.unwrap(),
            1200
        );
        let rows = app.list_scenes(false).unwrap();
        let order = rows
            .iter()
            .filter(|row| row.chapter_id == Some(chapter))
            .map(|row| row.scene.id)
            .collect::<Vec<_>>();
        assert_eq!(order, [scene, created]);
        assert!(
            app.list_snapshots(scene)
                .unwrap()
                .iter()
                .any(|snapshot| { snapshot.label == "Before splitting Scene document" })
        );

        drop(app);
        let reopened = WriterApp::open_project(&project).unwrap();
        assert_eq!(reopened.load_scene_text(scene).unwrap().0, prefix);
        assert_eq!(reopened.load_scene_text(created).unwrap().0, suffix);
        assert_eq!(
            reopened.get_scene_metadata(created).unwrap().title,
            selected
        );
        assert_eq!(
            reopened
                .get_scene_metadata(scene)
                .unwrap()
                .target_words
                .unwrap()
                + reopened
                    .get_scene_metadata(created)
                    .unwrap()
                    .target_words
                    .unwrap(),
            1200
        );
    }

    #[test]
    fn splitting_a_scene_rejects_stale_or_invalid_boundaries_without_new_scene() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("Novel");
        let mut app = WriterApp::create_project(&project, "Novel").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let scene = app.create_scene(chapter, "Opening", 0).unwrap();
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), "A café passage.")
            .unwrap();
        let (source, current_hash) = app.load_scene_text(scene).unwrap();
        let before = app.list_scenes(false).unwrap().len();

        assert!(
            app.split_scene_document(scene, &hash, 2, "Next", "A ", "café passage.")
                .is_err()
        );
        assert!(
            app.split_scene_document(
                scene,
                &current_hash,
                source.find('é').unwrap() + 1,
                "Next",
                "",
                ""
            )
            .is_err()
        );
        assert_eq!(app.list_scenes(false).unwrap().len(), before);
        assert_eq!(app.load_scene_text(scene).unwrap().0, source);
    }

    #[test]
    fn merging_adjacent_scenes_requires_conflict_confirmation_and_preserves_content_associations() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("Novel");
        let mut app = WriterApp::create_project(&project, "Novel").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let first = app.create_scene(chapter, "Opening", 0).unwrap();
        let second = app.create_scene(chapter, "Arrival", 1).unwrap();
        let trailing = app.create_scene(chapter, "Aftermath", 2).unwrap();
        let (_, first_hash) = app.load_scene_text(first).unwrap();
        app.save_scene_text(first, Some(&first_hash), "The **gate** opens.")
            .unwrap();
        let (_, second_hash) = app.load_scene_text(second).unwrap();
        app.save_scene_text(second, Some(&second_hash), "Mara enters.")
            .unwrap();
        let mut first_metadata = app.get_scene_metadata(first).unwrap();
        first_metadata.synopsis = "The gate opens".into();
        first_metadata.target_words = Some(600);
        app.update_scene_metadata(&first_metadata).unwrap();
        let mut second_metadata = app.get_scene_metadata(second).unwrap();
        second_metadata.synopsis = "Mara arrives".into();
        second_metadata.purpose = "Introduce the witness".into();
        second_metadata.target_words = Some(400);
        app.update_scene_metadata(&second_metadata).unwrap();
        let mara = app.create_character("Mara Vale").unwrap();
        let len = app.create_character("Len Orin").unwrap();
        app.set_scene_characters(first, &[(mara, ParticipationRole::Pov)])
            .unwrap();
        app.set_scene_characters(second, &[(len, ParticipationRole::Pov)])
            .unwrap();
        let mut first_metadata = app.get_scene_metadata(first).unwrap();
        first_metadata.pov_character = Some(mara);
        app.update_scene_metadata(&first_metadata).unwrap();
        let mut second_metadata = app.get_scene_metadata(second).unwrap();
        second_metadata.pov_character = Some(len);
        app.update_scene_metadata(&second_metadata).unwrap();
        let private_note = FieldId::new();
        app.define_custom_field(&CustomFieldDefinition {
            id: private_note,
            name: "Merge preservation note".into(),
            field_type: FieldType::Text,
            required: false,
            default_value: None,
            enum_values: Vec::new(),
            reference_kind: None,
        })
        .unwrap();
        app.set_custom_field(
            second,
            private_note,
            &FieldValue::Text("keep this metadata".into()),
        )
        .unwrap();
        let plot = app.create_plotline("Harbour conspiracy").unwrap();
        app.set_scene_plotlines(
            first,
            &[ScenePlotline {
                plotline_id: plot,
                role: "setup".into(),
                share_basis_points: None,
            }],
            WordAttributionPolicy::EqualShare,
        )
        .unwrap();

        let conflicts = app.scene_merge_conflicts(&[first, second]).unwrap();
        assert!(conflicts.iter().any(|conflict| conflict == "synopsis"));
        assert!(conflicts.iter().any(|conflict| conflict == "POV character"));
        assert!(!conflicts.iter().any(|conflict| conflict == "purpose"));
        assert!(
            app.merge_scene_documents(&[first, second], &[first_hash, second_hash.clone()], false)
                .is_err()
        );
        assert_eq!(app.load_scene_text(first).unwrap().0, "The **gate** opens.");
        assert_eq!(app.load_scene_text(second).unwrap().0, "Mara enters.");

        let hashes = [
            app.load_scene_text(first).unwrap().1,
            app.load_scene_text(second).unwrap().1,
        ];
        assert_eq!(
            app.merge_scene_documents(&[first, second], &hashes, true)
                .unwrap(),
            first
        );
        assert_eq!(
            app.load_scene_text(first).unwrap().0,
            "The **gate** opens.\n\nMara enters."
        );
        assert_eq!(
            app.get_scene_metadata(first).unwrap().target_words,
            Some(1000)
        );
        assert_eq!(
            app.get_scene_metadata(first).unwrap().purpose,
            "Introduce the witness"
        );
        assert_eq!(
            app.get_scene_metadata(first).unwrap().pov_character,
            Some(mara)
        );
        assert_eq!(app.scene_character_participation(first).unwrap().len(), 2);
        assert_eq!(
            app.scene_character_participation(first)
                .unwrap()
                .iter()
                .find(|(id, _)| *id == mara)
                .unwrap()
                .1,
            ParticipationRole::Pov
        );
        assert_eq!(
            app.scene_character_participation(first)
                .unwrap()
                .iter()
                .find(|(id, _)| *id == len)
                .unwrap()
                .1,
            ParticipationRole::Major
        );
        assert_eq!(
            app.scene_custom_field_values(first)
                .unwrap()
                .into_iter()
                .find(|(definition, _)| definition.id == private_note)
                .unwrap()
                .1,
            Some(FieldValue::Text("keep this metadata".into()))
        );
        assert_eq!(app.scene_plotline_links(first).unwrap().len(), 1);
        assert_eq!(app.list_scenes(false).unwrap().len(), 2);
        assert!(
            app.list_scenes(true)
                .unwrap()
                .iter()
                .any(|record| record.scene.id == second && record.scene.archived)
        );
        assert_eq!(app.load_scene_text(trailing).unwrap().0, "");
        drop(app);

        let reopened = WriterApp::open_project(&project).unwrap();
        assert_eq!(
            reopened.load_scene_text(first).unwrap().0,
            "The **gate** opens.\n\nMara enters."
        );
        assert_eq!(
            reopened.scene_character_participation(first).unwrap().len(),
            2
        );
        assert_eq!(reopened.list_scenes(false).unwrap().len(), 2);
    }

    #[test]
    fn scene_merge_undo_and_redo_restore_source_identity_content_and_metadata() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("Merge Undo");
        let mut app = WriterApp::create_project(&project, "Merge Undo").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let first = app.create_scene(chapter, "First", 0).unwrap();
        let second = app.create_scene(chapter, "Second", 1).unwrap();
        let (_, first_hash) = app.load_scene_text(first).unwrap();
        app.save_scene_text(first, Some(&first_hash), "First passage.")
            .unwrap();
        let (_, second_hash) = app.load_scene_text(second).unwrap();
        app.save_scene_text(second, Some(&second_hash), "Second passage.")
            .unwrap();
        let mut second_metadata = app.get_scene_metadata(second).unwrap();
        second_metadata.purpose = "Introduce the witness".into();
        second_metadata.target_words = Some(500);
        app.update_scene_metadata(&second_metadata).unwrap();
        let witness = app.create_character("Witness").unwrap();
        app.set_scene_characters(second, &[(witness, ParticipationRole::Major)])
            .unwrap();
        let field = FieldId::new();
        app.define_custom_field(&CustomFieldDefinition {
            id: field,
            name: "Evidence".into(),
            field_type: FieldType::Text,
            required: false,
            default_value: None,
            enum_values: Vec::new(),
            reference_kind: None,
        })
        .unwrap();
        app.set_custom_field(second, field, &FieldValue::Text("wet footprints".into()))
            .unwrap();

        let hashes = [
            app.load_scene_text(first).unwrap().1,
            app.load_scene_text(second).unwrap().1,
        ];
        app.merge_scene_documents(&[first, second], &hashes, true)
            .unwrap();
        assert!(app.has_scene_merge_undo());
        assert_eq!(app.list_scenes(false).unwrap().len(), 1);
        assert_eq!(
            app.load_scene_text(first).unwrap().0,
            "First passage.\n\nSecond passage."
        );

        assert_eq!(app.undo_last_scene_merge().unwrap(), Some(first));
        assert!(!app.has_scene_merge_undo());
        assert!(app.has_scene_merge_redo());
        let restored_scenes = app.list_scenes(false).unwrap();
        assert_eq!(restored_scenes.len(), 2);
        assert_eq!(
            restored_scenes
                .iter()
                .map(|record| record.scene.id)
                .collect::<Vec<_>>(),
            [first, second],
            "undo restores the original manuscript order"
        );
        assert_eq!(app.load_scene_text(first).unwrap().0, "First passage.");
        assert_eq!(app.load_scene_text(second).unwrap().0, "Second passage.");
        assert_eq!(
            app.get_scene_metadata(second).unwrap().purpose,
            "Introduce the witness"
        );
        assert_eq!(
            app.scene_character_participation(second).unwrap(),
            [(witness, ParticipationRole::Major)]
        );
        assert_eq!(
            app.scene_custom_field_values(second).unwrap()[0].1,
            Some(FieldValue::Text("wet footprints".into()))
        );

        assert_eq!(app.redo_last_scene_merge().unwrap(), Some(first));
        assert!(app.has_scene_merge_undo());
        assert!(!app.has_scene_merge_redo());
        assert_eq!(app.list_scenes(false).unwrap().len(), 1);
        assert_eq!(
            app.load_scene_text(first).unwrap().0,
            "First passage.\n\nSecond passage."
        );
    }

    #[test]
    fn scene_merge_undo_refuses_to_overwrite_post_merge_edits() {
        let dir = tempfile::tempdir().unwrap();
        let mut app =
            WriterApp::create_project(dir.path().join("Merge Conflict"), "Merge Conflict").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let first = app.create_scene(chapter, "First", 0).unwrap();
        let second = app.create_scene(chapter, "Second", 1).unwrap();
        let (_, first_hash) = app.load_scene_text(first).unwrap();
        app.save_scene_text(first, Some(&first_hash), "First passage.")
            .unwrap();
        let (_, second_hash) = app.load_scene_text(second).unwrap();
        app.save_scene_text(second, Some(&second_hash), "Second passage.")
            .unwrap();
        let hashes = [
            app.load_scene_text(first).unwrap().1,
            app.load_scene_text(second).unwrap().1,
        ];
        app.merge_scene_documents(&[first, second], &hashes, true)
            .unwrap();
        let (_, merged_hash) = app.load_scene_text(first).unwrap();
        app.save_scene_text(first, Some(&merged_hash), "Author's newer revision.")
            .unwrap();

        assert!(app.undo_last_scene_merge().is_err());
        assert_eq!(app.list_scenes(false).unwrap().len(), 1);
        assert_eq!(
            app.load_scene_text(first).unwrap().0,
            "Author's newer revision."
        );
        assert!(
            app.list_scenes(true)
                .unwrap()
                .iter()
                .any(|record| record.scene.id == second && record.scene.archived)
        );
    }

    #[test]
    fn failed_scene_merge_restores_primary_metadata_and_all_associations() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("Novel");
        let mut app = WriterApp::create_project(&project, "Novel").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let first = app.create_scene(chapter, "First", 0).unwrap();
        let second = app.create_scene(chapter, "Second", 1).unwrap();
        let (_, first_hash) = app.load_scene_text(first).unwrap();
        app.save_scene_text(first, Some(&first_hash), "First prose.")
            .unwrap();
        let (_, second_hash) = app.load_scene_text(second).unwrap();
        app.save_scene_text(second, Some(&second_hash), "Second prose.")
            .unwrap();

        let mara = app.create_character("Mara").unwrap();
        let len = app.create_character("Len").unwrap();
        app.set_scene_characters(first, &[(mara, ParticipationRole::Pov)])
            .unwrap();
        app.set_scene_characters(second, &[(len, ParticipationRole::Pov)])
            .unwrap();
        let first_plot = app.create_plotline("First plot").unwrap();
        let second_plot = app.create_plotline("Second plot").unwrap();
        app.set_scene_plotlines(
            first,
            &[ScenePlotline {
                plotline_id: first_plot,
                role: "setup".into(),
                share_basis_points: None,
            }],
            WordAttributionPolicy::EqualShare,
        )
        .unwrap();
        app.set_scene_plotlines(
            second,
            &[ScenePlotline {
                plotline_id: second_plot,
                role: "resolution".into(),
                share_basis_points: None,
            }],
            WordAttributionPolicy::EqualShare,
        )
        .unwrap();
        let first_event = app.add_event("First event", "").unwrap();
        let second_event = app.add_event("Second event", "").unwrap();
        app.link_event(first, first_event, "depicts").unwrap();
        app.link_event(second, second_event, "depends-on").unwrap();
        let note = FieldId::new();
        app.define_custom_field(&CustomFieldDefinition {
            id: note,
            name: "Merge rollback note".into(),
            field_type: FieldType::Text,
            required: false,
            default_value: None,
            enum_values: Vec::new(),
            reference_kind: None,
        })
        .unwrap();
        app.set_custom_field(second, note, &FieldValue::Text("only on second".into()))
            .unwrap();
        let mut second_metadata = app.get_scene_metadata(second).unwrap();
        second_metadata.purpose = "Second-only purpose".into();
        app.update_scene_metadata(&second_metadata).unwrap();

        let result = app.merge_scene_documents_with_hook(
            &[first, second],
            &[first_hash, second_hash],
            true,
            |stage| {
                if stage == "custom metadata" {
                    Err(AppError::Domain("injected merge failure".into()))
                } else {
                    Ok(())
                }
            },
        );
        assert!(result.is_err());
        assert_eq!(app.load_scene_text(first).unwrap().0, "First prose.");
        assert_eq!(app.load_scene_text(second).unwrap().0, "Second prose.");
        assert_eq!(app.get_scene_metadata(first).unwrap().purpose, "");
        assert_eq!(
            app.get_scene_metadata(second).unwrap().purpose,
            "Second-only purpose"
        );
        assert_eq!(
            app.scene_character_participation(first).unwrap(),
            [(mara, ParticipationRole::Pov)]
        );
        assert_eq!(
            app.scene_plotline_links(first)
                .unwrap()
                .iter()
                .map(|link| link.plotline_id)
                .collect::<Vec<_>>(),
            [first_plot]
        );
        assert_eq!(
            app.scene_event_links(first).unwrap(),
            [(first_event, "depicts".into())]
        );
        assert_eq!(
            app.scene_custom_field_values(first)
                .unwrap()
                .into_iter()
                .find(|(definition, _)| definition.id == note)
                .and_then(|(_, value)| value),
            None
        );
        assert_eq!(app.list_scenes(false).unwrap().len(), 2);
        assert_eq!(
            app.scene_character_participation(second).unwrap(),
            [(len, ParticipationRole::Pov)]
        );

        let first_hash = app.load_scene_text(first).unwrap().1;
        let second_hash = app.load_scene_text(second).unwrap().1;
        let result = app.merge_scene_documents_with_hook(
            &[first, second],
            &[first_hash, second_hash],
            true,
            |stage| {
                if stage == "archive" {
                    Err(AppError::Domain("injected post-archive failure".into()))
                } else {
                    Ok(())
                }
            },
        );
        assert!(result.is_err());
        assert_eq!(app.list_scenes(false).unwrap().len(), 2);
        assert_eq!(app.load_scene_text(first).unwrap().0, "First prose.");
        assert_eq!(app.load_scene_text(second).unwrap().0, "Second prose.");
        assert_eq!(
            app.scene_event_links(first).unwrap(),
            [(first_event, "depicts".into())]
        );
        assert_eq!(
            app.scene_character_participation(first).unwrap(),
            [(mara, ParticipationRole::Pov)]
        );
        assert_eq!(
            app.scene_plotline_links(first)
                .unwrap()
                .iter()
                .map(|link| link.plotline_id)
                .collect::<Vec<_>>(),
            [first_plot]
        );
        assert_eq!(
            app.scene_custom_field_values(first)
                .unwrap()
                .into_iter()
                .find(|(definition, _)| definition.id == note)
                .and_then(|(_, value)| value),
            None
        );
    }

    #[test]
    fn one_off_compile_publication_protects_sources_and_requires_explicit_overwrite() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("Novel");
        let mut app = WriterApp::create_project(&project, "Novel").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let scene = app.create_scene(chapter, "Scene", 0).unwrap();
        let (_, source_hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&source_hash), "Canonical source text.")
            .unwrap();
        let (source, expected_hash) = app.load_scene_text(scene).unwrap();
        let mut artifact = app
            .compile_artifact(story_document::CompileFormat::Markdown, false)
            .unwrap();
        artifact
            .diagnostics
            .push(story_document::CompileDiagnostic {
                code: "TESTGEN".into(),
                category: "renderer".into(),
                effective_level: None,
                severity: story_document::DiagnosticSeverity::Warning,
                message: "Generated TeX diagnostic".into(),
                remediation_hint: None,
                source_entity_id: None,
                source_range: None,
                generated_file: Some("lualatex.log".into()),
                generated_line: Some(2),
                suppressed_by: None,
                suppressed: false,
            });
        let source_path = app
            .list_project_symbols()
            .unwrap()
            .into_iter()
            .find(|symbol| symbol.entity_id == scene.to_string())
            .unwrap()
            .source_path
            .unwrap();
        let canonical = project.join(source_path);
        assert!(
            app.publish_compile_artifact(&canonical, &artifact, true)
                .is_err()
        );
        assert_eq!(
            app.load_scene_text(scene).unwrap(),
            (source.clone(), expected_hash.clone())
        );

        let output = project.join("exports/one-off.md");
        let files = app
            .publish_compile_artifact(&output, &artifact, false)
            .unwrap();
        assert!(app.list_compile_results().unwrap().iter().any(|record| {
            record.succeeded
                && record.version == 6
                && record.diagnostics.iter().any(|diagnostic| {
                    diagnostic.code == "TESTGEN"
                        && diagnostic.generated_file.as_deref() == Some("lualatex.log")
                        && diagnostic.generated_line == Some(2)
                })
        }));
        assert_eq!(files.len(), 2);
        let original = fs::read(&output).unwrap();
        assert!(
            app.publish_compile_artifact(&output, &artifact, false)
                .is_err()
        );
        assert_eq!(fs::read(&output).unwrap(), original);
        assert!(
            app.publish_compile_artifact(&output, &artifact, true)
                .is_ok()
        );
        assert_eq!(app.load_scene_text(scene).unwrap(), (source, expected_hash));

        let edition_output = project.join("exports/edition.md");
        let sidecar_name = "edition.md.spellcheck.json".to_owned();
        let sidecar_bytes = br#"[{"scene":"reviewed"}]"#.to_vec();
        let published = app
            .publish_compile_artifact_with_sidecars(
                &edition_output,
                &artifact,
                false,
                &[(sidecar_name.clone(), sidecar_bytes.clone())],
            )
            .unwrap();
        assert_eq!(published.len(), 3);
        let sidecar = project.join("exports").join(&sidecar_name);
        assert_eq!(fs::read(&sidecar).unwrap(), sidecar_bytes);
        assert!(
            app.publish_compile_artifact_with_sidecars(
                &edition_output,
                &artifact,
                false,
                &[(sidecar_name, b"replacement".to_vec())],
            )
            .is_err()
        );
        assert_eq!(fs::read(&sidecar).unwrap(), br#"[{"scene":"reviewed"}]"#);
        assert!(
            app.publish_compile_artifact_with_sidecars(
                project.join("exports/unsafe.md"),
                &artifact,
                false,
                &[("../outside.json".into(), b"escape".to_vec())],
            )
            .is_err()
        );
        let results = app.list_compile_results().unwrap();
        assert!(results.iter().any(|record| {
            record.configuration == "One-off Compile"
                && record.format.as_deref() == Some("MD")
                && record.succeeded
                && record
                    .outputs
                    .iter()
                    .any(|path| path.ends_with("one-off.md"))
        }));
        assert!(results.iter().any(|record| {
            record.configuration == "One-off Compile"
                && record.format.as_deref() == Some("MD")
                && !record.succeeded
                && record
                    .error
                    .as_deref()
                    .is_some_and(|message| message.contains("already exists"))
        }));
    }

    #[test]
    fn compile_publication_journal_rolls_back_after_crash_and_project_relocation() {
        let directory = tempfile::tempdir().unwrap();
        let project = directory.path().join("Journal project");
        let app = WriterApp::create_project(&project, "Journal project").unwrap();
        let project_id = app.get_project().unwrap().id;
        let first = project.join("exports/book.epub");
        let second = project.join("exports/book.epub.source-map.json");
        fs::create_dir_all(first.parent().unwrap()).unwrap();
        fs::write(&first, b"previous epub").unwrap();
        let files = vec![
            (first.clone(), b"proposed epub".to_vec()),
            (second.clone(), b"proposed source map".to_vec()),
        ];
        assert!(
            publish_compile_file_set_with_failpoint(
                &project,
                project_id,
                &files,
                Some(CompilePublishFailpoint::OutputPublished(0)),
            )
            .is_err()
        );
        assert_eq!(fs::read(&first).unwrap(), b"proposed epub");
        assert!(!second.exists());
        drop(app);

        let relocated = directory.path().join("Moved project");
        fs::rename(&project, &relocated).unwrap();
        let reopened = WriterApp::open_project(&relocated).unwrap();
        assert_eq!(
            fs::read(relocated.join("exports/book.epub")).unwrap(),
            b"previous epub"
        );
        assert!(!relocated.join("exports/book.epub.source-map.json").exists());
        // This fixture was created at the current schema version, so opening
        // it must not claim that a migration backup was made. The compile
        // journal recovery is established by the restored output bytes and
        // removal of the journal and sidecars below.
        assert!(reopened.compile_recovery_notice().is_none());
        assert!(!compile_publication_journal_path(&relocated).exists());
        assert!(
            fs::read_dir(relocated.join("exports"))
                .unwrap()
                .all(|entry| !entry
                    .unwrap()
                    .file_name()
                    .to_string_lossy()
                    .contains("writers-ide-compile-"))
        );
    }

    #[test]
    fn compile_publication_journal_finishes_committed_cleanup_and_preserves_conflicts() {
        let directory = tempfile::tempdir().unwrap();
        let project = directory.path().join("Committed project");
        let app = WriterApp::create_project(&project, "Committed project").unwrap();
        let project_id = app.get_project().unwrap().id;
        let output = project.join("exports/book.epub");
        fs::create_dir_all(output.parent().unwrap()).unwrap();
        fs::write(&output, b"previous").unwrap();
        let files = vec![(output.clone(), b"committed".to_vec())];
        assert!(
            publish_compile_file_set_with_failpoint(
                &project,
                project_id,
                &files,
                Some(CompilePublishFailpoint::CommitWritten),
            )
            .is_err()
        );
        drop(app);
        let reopened = WriterApp::open_project(&project).unwrap();
        assert_eq!(fs::read(&output).unwrap(), b"committed");
        // A newly created current-schema project has no upgrade backup. The
        // committed journal recovery is established by the output bytes and
        // cleanup assertions below; migration-backup verification belongs to
        // the dedicated storage migration tests.
        assert!(reopened.compile_recovery_notice().is_none());
        assert!(!compile_publication_journal_path(&project).exists());
        drop(reopened);

        let project = directory.path().join("Conflict project");
        let app = WriterApp::create_project(&project, "Conflict project").unwrap();
        let project_id = app.get_project().unwrap().id;
        let output = project.join("exports/book.epub");
        fs::create_dir_all(output.parent().unwrap()).unwrap();
        fs::write(&output, b"previous").unwrap();
        let files = vec![(output.clone(), b"proposed".to_vec())];
        assert!(
            publish_compile_file_set_with_failpoint(
                &project,
                project_id,
                &files,
                Some(CompilePublishFailpoint::IntentWritten),
            )
            .is_err()
        );
        fs::write(&output, b"external edit").unwrap();
        drop(app);
        let app = WriterApp::open_project(&project).unwrap();
        let notice = app.compile_recovery_notice().unwrap();
        assert!(notice.contains("conflicting versions"));
        assert_eq!(fs::read(&output).unwrap(), b"external edit");
        let recovery_files = fs::read_dir(output.parent().unwrap())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect::<Vec<_>>();
        assert!(recovery_files.iter().any(|name| name.ends_with(".old")));
        assert!(compile_publication_journal_path(&project).exists());
        let artifact = app
            .compile_artifact(story_document::CompileFormat::Markdown, false)
            .unwrap();
        assert!(
            app.publish_compile_artifact(&output, &artifact, true)
                .unwrap_err()
                .to_string()
                .contains("conflicting versions")
        );
        assert_eq!(fs::read(&output).unwrap(), b"external edit");
        fs::write(&output, b"previous").unwrap();
        assert_eq!(app.retry_compile_publication_recovery().unwrap(), None);
        assert_eq!(fs::read(&output).unwrap(), b"previous");
        assert!(!compile_publication_journal_path(&project).exists());
    }

    #[cfg(unix)]
    #[test]
    fn one_off_compile_publication_rejects_symlinked_output_directories() {
        use std::os::unix::fs::symlink;
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("Novel");
        let mut app = WriterApp::create_project(&project, "Novel").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let scene = app.create_scene(chapter, "Scene", 0).unwrap();
        let artifact = app
            .compile_artifact(story_document::CompileFormat::Markdown, false)
            .unwrap();
        let outside = dir.path().join("outside");
        fs::create_dir(&outside).unwrap();
        fs::remove_dir(project.join("exports")).unwrap();
        symlink(&outside, project.join("exports")).unwrap();
        assert!(
            app.publish_compile_artifact(project.join("exports/escaped.md"), &artifact, false)
                .is_err()
        );
        assert!(fs::read_dir(outside).unwrap().next().is_none());
        assert!(app.load_scene_text(scene).unwrap().0.is_empty());
    }

    #[test]
    fn staged_manuscript_import_creates_scenes_and_provenance() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(dir.path().join("Imported"), "Imported").unwrap();
        let staging = story_import::ManuscriptStaging {
            source_type: story_import::SourceType::Rtf,
            source_path: "/fixtures/source.rtf".into(),
            source_fingerprint: "a".repeat(64),
            title: "Source book".into(),
            units: vec![story_import::ManuscriptUnit {
                source_document_id: "source.rtf:unit:0".into(),
                title: "Opening scene".into(),
                heading_level: None,
                body_markdown: "Imported prose.".into(),
                unsupported: vec!["Formatting needs review".into()],
            }],
            warnings: Vec::new(),
            unsupported: vec!["Some formatting is unsupported".into()],
        };
        let (run, scenes) = app.import_staged_manuscript(&staging).unwrap();
        assert_eq!(scenes.len(), 1);
        assert_eq!(app.load_scene_text(scenes[0]).unwrap().0, "Imported prose.");
        let summary = app.get_import_run_summary(run).unwrap();
        assert_eq!(summary.source_items, 1);
        assert_eq!(summary.provenance_records, 2);
        assert_eq!(summary.status, "incomplete");
    }

    #[test]
    fn staged_import_applies_project_unicode_policy_and_records_feedback() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(dir.path().join("Imported"), "Imported").unwrap();
        let mut policy = app.unicode_hygiene_policy().unwrap();
        policy.default = story_core::unicode_hygiene::UnicodeInputPolicy::Normalise;
        app.set_unicode_hygiene_policy(&policy).unwrap();
        let source = dir.path().join("source.txt");
        fs::write(&source, b"First\r\nSecond").unwrap();
        let staging = story_import::ManuscriptStaging {
            source_type: story_import::SourceType::PlainText,
            source_path: source.display().to_string(),
            source_fingerprint: format!("{:x}", Sha256::digest(fs::read(&source).unwrap())),
            title: "Source book".into(),
            units: vec![story_import::ManuscriptUnit {
                source_document_id: "source.txt:unit:0".into(),
                title: "Opening".into(),
                heading_level: None,
                body_markdown: "First\r\nSecond".into(),
                unsupported: Vec::new(),
            }],
            warnings: Vec::new(),
            unsupported: Vec::new(),
        };

        let (run, scenes) = app.import_staged_manuscript(&staging).unwrap();

        assert_eq!(app.load_scene_text(scenes[0]).unwrap().0, "First\nSecond");
        assert_eq!(fs::read(&source).unwrap(), b"First\r\nSecond");
        let summary = app.get_import_run_summary(run).unwrap();
        assert_eq!(summary.status, "completed");
        assert!(summary.warnings.contains("Unicode import policy applied 1"));
    }

    #[test]
    fn unicode_diagnostics_inspect_external_manuscript_changes_without_rewriting_them() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("Novel");
        let mut app = WriterApp::create_project(&project, "Novel").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let scene = app.create_scene(chapter, "Opening", 0).unwrap();
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), "Original prose.")
            .unwrap();
        let scene_external = "Externally revised\u{200b} prose.";
        let scene_path = project.join(format!("manuscript/{scene}.md"));
        fs::write(&scene_path, scene_external).unwrap();
        let direct_prose = app
            .create_content_unit(
                ContentUnitKind::ChapterBody,
                "Chapter",
                Some(chapter),
                0,
                None,
            )
            .unwrap();
        let (_, hash) = app.load_content_unit_text(direct_prose).unwrap();
        app.save_content_unit_text(direct_prose, Some(&hash), "Original chapter prose.")
            .unwrap();
        let prose_external = "Externally revised\u{202f} chapter prose.";
        let prose_path = project.join(format!("manuscript/content-{direct_prose}.md"));
        fs::write(&prose_path, prose_external).unwrap();

        let diagnostics = app.compile_diagnostics().unwrap();

        assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "external-manuscript-change"
                && diagnostic.source_entity_id.as_deref() == Some(scene.to_string().as_str())
        }));
        assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic.category == "unicode-hygiene"
                && diagnostic.code == "external-unicode-u200b"
                && diagnostic.source_entity_id.as_deref() == Some(scene.to_string().as_str())
        }));
        assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic.category == "unicode-hygiene"
                && diagnostic.code == "external-unicode-u202f"
                && diagnostic.source_entity_id.as_deref() == Some(direct_prose.to_string().as_str())
        }));
        assert_eq!(app.get_scene(scene).unwrap().scene.title, "Opening");
        assert_eq!(
            app.external_manuscript_text_versions()
                .unwrap()
                .into_iter()
                .find(|document| document.document_id == scene.to_string())
                .unwrap()
                .text,
            scene_external
        );
        assert!(app.load_scene_text(scene).is_err());
        assert!(
            app.compile_artifact(story_document::CompileFormat::Markdown, false)
                .is_err()
        );
        assert_eq!(fs::read_to_string(scene_path).unwrap(), scene_external);
        assert_eq!(fs::read_to_string(prose_path).unwrap(), prose_external);
    }

    #[test]
    fn text_and_org_staging_import_into_scenes_without_touching_source_files() {
        let dir = tempfile::tempdir().unwrap();
        let plain = dir.path().join("outside.txt");
        let org = dir.path().join("outline.org");
        fs::write(&plain, "Outside reference prose.\n\nSecond paragraph.").unwrap();
        fs::write(&org, "* Opening\n\nAn /important/ beat.").unwrap();
        let plain_before = fs::read(&plain).unwrap();
        let org_before = fs::read(&org).unwrap();
        let plain_staging = story_import::inspect_manuscript(&plain).unwrap();
        let org_staging = story_import::inspect_manuscript(&org).unwrap();
        let mut app = WriterApp::create_project(dir.path().join("Imported"), "Imported").unwrap();

        let (plain_run, plain_scenes) = app.import_staged_manuscript(&plain_staging).unwrap();
        let (org_run, org_scenes) = app.import_staged_manuscript(&org_staging).unwrap();

        assert_eq!(plain_scenes.len(), 1);
        assert_eq!(org_scenes.len(), 1);
        assert_eq!(
            app.load_scene_text(plain_scenes[0]).unwrap().0,
            "Outside reference prose.\n\nSecond paragraph."
        );
        assert!(
            app.load_scene_text(org_scenes[0])
                .unwrap()
                .0
                .contains("*important*")
        );
        assert_eq!(
            app.get_import_run_summary(plain_run).unwrap().status,
            "completed"
        );
        assert_eq!(
            app.get_import_run_summary(org_run).unwrap().status,
            "completed"
        );
        assert_eq!(fs::read(plain).unwrap(), plain_before);
        assert_eq!(fs::read(org).unwrap(), org_before);
    }

    #[test]
    fn org_heading_import_maps_level_one_to_chapters_and_level_two_to_scenes() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("outline.org");
        fs::write(
            &source,
            "* Act One\nIntroduction prose.\n** Opening\nThe door opens.\n** Decision\nMara chooses.",
        )
        .unwrap();
        let preview = story_import::inspect_text_document(
            &source,
            story_import::OrgImportMode::HeadingHierarchy,
        )
        .unwrap();
        let staging = story_import::ManuscriptStaging {
            source_type: story_import::SourceType::Org,
            source_path: preview.source_path,
            source_fingerprint: preview.source_fingerprint,
            title: preview.title,
            units: preview
                .units
                .into_iter()
                .map(|unit| story_import::ManuscriptUnit {
                    source_document_id: unit.source_document_id,
                    title: unit.title,
                    heading_level: unit.heading_level,
                    body_markdown: unit.body_markdown,
                    unsupported: Vec::new(),
                })
                .collect(),
            warnings: preview.warnings,
            unsupported: preview.unsupported,
        };
        let mut app = WriterApp::create_project(dir.path().join("Imported"), "Imported").unwrap();
        let (_, scenes) = app.import_staged_manuscript(&staging).unwrap();
        let chapters = app
            .list_structural_nodes()
            .unwrap()
            .into_iter()
            .filter(|node| node.kind == "chapter")
            .collect::<Vec<_>>();
        assert_eq!(chapters.len(), 1);
        assert_eq!(chapters[0].title, "Act One");
        assert_eq!(scenes.len(), 3);
        assert!(
            scenes
                .iter()
                .all(|scene| app.get_scene(*scene).unwrap().chapter_id == Some(chapters[0].id))
        );
        assert!(
            scenes
                .iter()
                .any(|scene| { app.get_scene(*scene).unwrap().scene.title == "Opening" })
        );
        assert!(
            scenes
                .iter()
                .any(|scene| { app.get_scene(*scene).unwrap().scene.title == "Decision" })
        );
    }

    #[test]
    fn scrivener_preview_import_preserves_hierarchy_prose_research_and_provenance() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("SeriesBook.scriv");
        let scene_files = source.join("Files/Data/scene-1");
        let scene_two_files = source.join("Files/Data/scene-2");
        let section_files = source.join("Files/Data/section-1");
        let chapter_files = source.join("Files/Data/chapter-1");
        fs::create_dir_all(&scene_files).unwrap();
        fs::create_dir_all(&scene_two_files).unwrap();
        fs::create_dir_all(&section_files).unwrap();
        fs::create_dir_all(&chapter_files).unwrap();
        fs::write(
            source.join("SeriesBook.scrivx"),
            r#"<ScrivenerProject Version="2.0"><StatusSettings><StatusItems><Status ID="3">Final Draft</Status></StatusItems></StatusSettings><Binder>
              <BinderItem UUID="section-1" Type="Folder"><Title>Part One</Title><Children/></BinderItem>
                <BinderItem UUID="chapter-1" Type="DraftFolder"><Title>Chapter One</Title><IncludeInCompile>No</IncludeInCompile><Children>
                  <BinderItem UUID="scene-1" Type="Text"><Title>Opening</Title><IncludeInCompile>Yes</IncludeInCompile><Children/></BinderItem>
                  <BinderItem UUID="scene-2" Type="Text"><Title>Decision</Title><MetaData><Status>3</Status></MetaData><Children/></BinderItem>
                </Children></BinderItem>
              <BinderItem UUID="research-1" Type="Folder"><Title>Research</Title><Children/></BinderItem>
            </Binder></ScrivenerProject>"#,
        )
        .unwrap();
        fs::write(
            scene_files.join("content.rtf"),
            concat!(
                r#"{\rtf1\ansi Élodie"#,
                "\u{200b}",
                r#" entered.\par # Not a heading\par - Not a list item\par > Not a quotation\par `Not code`\par 1. Not a numbered list\par {\field{\*\fldinst HYPERLINK "https://example.org/source"}{\fldrslt source}} {\pict\pngblip\picw1\pich1 89504e470d0a1a0a}}"#
            ),
        )
        .unwrap();
        fs::write(
            section_files.join("content.rtf"),
            r"{\rtf1\ansi Part introduction.}",
        )
        .unwrap();
        fs::write(
            chapter_files.join("content.rtf"),
            r"{\rtf1\ansi Chapter introduction.}",
        )
        .unwrap();
        fs::write(scene_files.join("synopsis.txt"), "The door opens").unwrap();
        fs::write(
            scene_two_files.join("content.rtf"),
            r"{\rtf1\ansi The choice is made.}",
        )
        .unwrap();
        let source_before = story_import::inspect_scrivener_project(&source).unwrap();
        let source_fingerprint = source_before.source_fingerprint.clone();
        let mut app = WriterApp::create_project(dir.path().join("Imported"), "Imported").unwrap();
        let mut unicode_policy = app.unicode_hygiene_policy().unwrap();
        unicode_policy.default = story_core::unicode_hygiene::UnicodeInputPolicy::Review;
        app.set_unicode_hygiene_policy(&unicode_policy).unwrap();
        let inventory = story_import::inspect_scrivener_project(&source).unwrap();
        assert_eq!(
            inventory.status_labels.get("3").map(String::as_str),
            Some("Final Draft")
        );
        assert_eq!(
            inventory
                .items
                .iter()
                .find(|item| item.source_document_id == "scene-2")
                .and_then(|item| item.fields.get("Status"))
                .map(String::as_str),
            Some("3")
        );
        let mut plan = story_import::ScrivenerImportPlan::proposed(&inventory);
        plan.decisions
            .iter_mut()
            .find(|decision| decision.source_document_id == "chapter-1")
            .unwrap()
            .destination_kind = story_import::ScrivenerDestinationKind::Chapter;
        plan.decisions
            .iter_mut()
            .find(|decision| decision.source_document_id == "scene-1")
            .unwrap()
            .destination_kind = story_import::ScrivenerDestinationKind::Scene;
        plan.decisions
            .iter_mut()
            .find(|decision| decision.source_document_id == "scene-2")
            .unwrap()
            .destination_kind = story_import::ScrivenerDestinationKind::Scene;
        plan.decisions
            .iter_mut()
            .find(|decision| decision.source_document_id == "section-1")
            .unwrap()
            .destination_kind = story_import::ScrivenerDestinationKind::Section;
        assert!(
            plan.preview(&inventory)
                .unwrap()
                .unresolved_source_ids
                .is_empty()
        );

        let (run, scenes) = app
            .import_scrivener_inventory(&inventory, &plan, story_import::ScrivenerImportMode::Both)
            .unwrap();
        assert_eq!(scenes.len(), 2);
        let imported_scene_text = app.load_scene_text(scenes[0]).unwrap().0;
        assert!(imported_scene_text.contains("Élodie\u{200b} entered."));
        assert!(imported_scene_text.contains(r"\# Not a heading"));
        assert!(imported_scene_text.contains(r"\- Not a list item"));
        assert!(imported_scene_text.contains(r"\> Not a quotation"));
        assert!(imported_scene_text.contains(r"\`Not code\`"));
        assert!(imported_scene_text.contains(r"1\. Not a numbered list"));
        assert!(imported_scene_text.contains("[source](https://example.org/source)"));
        let image_hash = format!("{:x}", Sha256::digest(b"\x89PNG\r\n\x1a\n"));
        let image_path = dir
            .path()
            .join(format!("Imported/attachments/scrivener-{image_hash}.png"));
        assert_eq!(fs::read(image_path).unwrap(), b"\x89PNG\r\n\x1a\n");
        assert!(imported_scene_text.contains(&format!(
            "![Illustration](attachments/scrivener-{image_hash}.png)"
        )));
        let content_units = app.list_content_units(false).unwrap();
        let section_body = content_units
            .iter()
            .find(|unit| unit.title == "Part One")
            .unwrap();
        let chapter_body = content_units
            .iter()
            .find(|unit| unit.title == "Chapter One")
            .unwrap();
        assert_eq!(
            app.load_content_unit_text(section_body.id).unwrap().0,
            "Part introduction."
        );
        assert_eq!(
            app.load_content_unit_text(chapter_body.id).unwrap().0,
            "Chapter introduction."
        );
        assert!(!chapter_body.included);
        let compiled = app
            .compile_artifact(story_document::CompileFormat::Markdown, false)
            .unwrap();
        let compiled = String::from_utf8(compiled.bytes).unwrap();
        assert!(!compiled.contains("Chapter introduction."));
        assert!(compiled.contains("Élodie\u{200b} entered."));
        let scene = app.get_scene(scenes[0]).unwrap();
        assert_eq!(scene.scene.status, SceneStatus::Imported);
        assert_eq!(scene.scene.synopsis, "The door opens");
        assert_eq!(
            app.get_scene(scenes[1]).unwrap().scene.status,
            SceneStatus::Complete
        );
        assert_eq!(app.list_structural_nodes().unwrap().len(), 2);
        assert_eq!(app.list_reading_documents().unwrap().len(), 1);
        if std::process::Command::new("pandoc")
            .arg("--version")
            .output()
            .is_ok()
        {
            let artifact = app
                .compile_artifact(story_document::CompileFormat::Html, false)
                .unwrap();
            let html = String::from_utf8(artifact.bytes).unwrap();
            assert!(html.contains("# Not a heading"));
            assert!(html.contains("- Not a list item"));
            assert!(!html.contains("<h1># Not a heading"));
            assert!(!html.contains("<li>- Not a list item"));
        }
        assert_eq!(
            story_import::inspect_scrivener_project(&source)
                .unwrap()
                .source_fingerprint,
            source_fingerprint
        );
        let snapshot_root = app.project_root().join("research/imported_sources");
        let snapshots = fs::read_dir(snapshot_root).unwrap().count();
        assert_eq!(snapshots, 1);
        let summary = app.get_import_run_summary(run).unwrap();
        assert_eq!(summary.source_items, 5);
        assert_eq!(summary.provenance_records, 7);
        assert_eq!(summary.status, "incomplete");
        assert!(summary.warnings.contains("Unicode review:"));
        assert!(
            summary
                .source_identifier
                .starts_with("research/imported_sources/")
        );
    }

    #[test]
    fn scrivener_ambiguous_planning_material_is_preserved_but_never_enters_compile_ir() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("Safe Import.scriv");
        for id in ["scene-1", "excluded-scene", "private-notes"] {
            fs::create_dir_all(source.join("Files/Data").join(id)).unwrap();
        }
        fs::write(
            source.join("Safe Import.scrivx"),
            r#"<ScrivenerProject Version="2.0"><Binder>
              <BinderItem UUID="draft-root" Type="DraftFolder"><Title>Working Draft</Title><Children>
                <BinderItem UUID="chapter-1" Type="Folder"><Title>Opening</Title><Children>
                  <BinderItem UUID="scene-1" Type="Text"><Title>First Scene</Title><IncludeInCompile>Yes</IncludeInCompile><Children/></BinderItem>
                  <BinderItem UUID="excluded-scene" Type="Text"><Title>Excluded Draft</Title><IncludeInCompile>No</IncludeInCompile><Children/></BinderItem>
                </Children></BinderItem>
              </Children></BinderItem>
              <BinderItem UUID="planning-folder" Type="Folder"><Title>Character Profiles</Title><Children>
                <BinderItem UUID="private-notes" Type="Text"><Title>Private Character Notes</Title><IncludeInCompile>Yes</IncludeInCompile><Children/></BinderItem>
              </Children></BinderItem>
            </Binder></ScrivenerProject>"#,
        )
        .unwrap();
        fs::write(
            source.join("Files/Data/scene-1/content.rtf"),
            r#"{\rtf1\ansi PUBLICMANUSCRIPTSENTINEL}"#,
        )
        .unwrap();
        fs::write(
            source.join("Files/Data/private-notes/content.rtf"),
            r#"{\rtf1\ansi PRIVATEPLANNINGSENTINEL}"#,
        )
        .unwrap();
        fs::write(
            source.join("Files/Data/excluded-scene/content.rtf"),
            r#"{\rtf1\ansi RETAINEDBUTEXCLUDEDSENTINEL}"#,
        )
        .unwrap();

        let inventory = story_import::inspect_scrivener_project(&source).unwrap();
        let mut plan = story_import::ScrivenerImportPlan::proposed(&inventory);
        for (id, kind) in [
            (
                "draft-root",
                story_import::ScrivenerDestinationKind::Section,
            ),
            ("chapter-1", story_import::ScrivenerDestinationKind::Chapter),
        ] {
            plan.decisions
                .iter_mut()
                .find(|decision| decision.source_document_id == id)
                .unwrap()
                .destination_kind = kind;
        }
        assert_eq!(
            plan.decisions
                .iter()
                .find(|decision| decision.source_document_id == "private-notes")
                .unwrap()
                .destination_kind,
            story_import::ScrivenerDestinationKind::Research
        );

        let mut app = WriterApp::create_project(dir.path().join("Imported"), "Imported").unwrap();
        let (_, scenes) = app
            .import_scrivener_inventory(&inventory, &plan, story_import::ScrivenerImportMode::Both)
            .unwrap();
        assert_eq!(scenes.len(), 2);
        assert!(
            app.load_scene_text(scenes[0])
                .unwrap()
                .0
                .contains("PUBLICMANUSCRIPTSENTINEL")
        );
        assert!(
            app.list_reading_documents()
                .unwrap()
                .iter()
                .any(|document| { document.extracted_text.contains("PRIVATEPLANNINGSENTINEL") })
        );

        let excluded = app
            .list_scenes(false)
            .unwrap()
            .into_iter()
            .find(|row| row.scene.title == "Excluded Draft")
            .unwrap()
            .scene
            .id;
        assert!(!app.scene_is_included(excluded).unwrap());
        assert!(
            app.load_scene_text(excluded)
                .unwrap()
                .0
                .contains("RETAINEDBUTEXCLUDEDSENTINEL")
        );
        let default_compile = app
            .compile_artifact(story_document::CompileFormat::Markdown, false)
            .unwrap();
        let default_compile = String::from_utf8(default_compile.bytes).unwrap();
        assert!(default_compile.contains("PUBLICMANUSCRIPTSENTINEL"));
        assert!(!default_compile.contains("RETAINEDBUTEXCLUDEDSENTINEL"));

        let assembly = app.create_assembly("Publication").unwrap();
        app.add_assembly_scene(assembly, scenes[0], 0).unwrap();
        let ir = app.compile_assembly_ir(assembly).unwrap();
        let compiled = ir.render_markdown().0;
        assert!(compiled.contains("PUBLICMANUSCRIPTSENTINEL"));
        assert!(!compiled.contains("PRIVATEPLANNINGSENTINEL"));
    }

    #[test]
    fn scrivener_selected_matter_is_imported_as_editable_private_by_default_content() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("Matter.scriv");
        for id in ["front-id", "back-id"] {
            fs::create_dir_all(source.join("Files/Data").join(id)).unwrap();
        }
        fs::create_dir_all(source.join("Settings/Compile Formats")).unwrap();
        fs::write(
            source.join("Matter.scrivx"),
            r#"<ScrivenerProject Version="2.0"><Binder>
              <BinderItem UUID="draft" Type="DraftFolder"><Title>Draft</Title><Children>
                <BinderItem UUID="front-id" Type="Text"><Title>Opening Matter</Title><IncludeInCompile>No</IncludeInCompile><SectionType>matter-type</SectionType><Children/></BinderItem>
                <BinderItem UUID="back-id" Type="Text"><Title>Retailer Back Matter</Title><IncludeInCompile>No</IncludeInCompile><SectionType>matter-type</SectionType><Children/></BinderItem>
              </Children></BinderItem>
            </Binder></ScrivenerProject>"#,
        )
        .unwrap();
        fs::write(
            source.join("Settings/compile.xml"),
            r#"<CompileSettings><ProjectSettings><Content Scope="Included"/></ProjectSettings><FormatSettings>
              <Format ID="ebook"><SectionLayouts><Type ID="matter-type">ebook-matter-layout</Type></SectionLayouts><FrontAndBackMatter><DefaultFrontMatter Add="Yes">front-id</DefaultFrontMatter><DefaultBackMatter Add="Yes">back-id</DefaultBackMatter></FrontAndBackMatter></Format>
              <Format ID="kobo"><SectionLayouts><Type ID="matter-type">kobo-matter-layout</Type></SectionLayouts><FrontAndBackMatter><DefaultFrontMatter Add="No">front-id</DefaultFrontMatter><DefaultBackMatter Add="Yes">back-id</DefaultBackMatter></FrontAndBackMatter></Format>
            </FormatSettings></CompileSettings>"#,
        )
        .unwrap();
        fs::write(
            source.join("Settings/Compile Formats/ebook.scrformat"),
            r#"<CompileFormat ID="ebook"><Layouts><Layout ID="ebook-matter-layout" Name="Matter heading only"><Include Titles="Yes" Text="No"/></Layout></Layouts><Statistics><ExcludeFrontMatter>Yes</ExcludeFrontMatter><ExcludeBackMatter>Yes</ExcludeBackMatter></Statistics></CompileFormat>"#,
        )
        .unwrap();
        fs::write(
            source.join("Settings/Compile Formats/kobo.scrformat"),
            r#"<CompileFormat ID="kobo"><Layouts><Layout ID="kobo-matter-layout" Name="Matter body only"><Include Titles="No" Text="Yes"/></Layout></Layouts></CompileFormat>"#,
        )
        .unwrap();
        fs::write(
            source.join("Files/Data/front-id/content.rtf"),
            r"{\rtf1\ansi FRONTMATTERPRIVATETEST}",
        )
        .unwrap();
        fs::write(
            source.join("Files/Data/back-id/content.rtf"),
            r"{\rtf1\ansi BACKMATTERPRIVATETEST}",
        )
        .unwrap();

        let inventory = story_import::inspect_scrivener_project(&source).unwrap();
        let mut plan = story_import::ScrivenerImportPlan::proposed(&inventory);
        plan.decisions
            .iter_mut()
            .find(|decision| decision.source_document_id == "draft")
            .unwrap()
            .destination_kind = story_import::ScrivenerDestinationKind::Section;
        assert_eq!(
            plan.decisions
                .iter()
                .find(|decision| decision.source_document_id == "front-id")
                .unwrap()
                .destination_kind,
            story_import::ScrivenerDestinationKind::FrontMatter
        );
        assert_eq!(
            plan.decisions
                .iter()
                .find(|decision| decision.source_document_id == "back-id")
                .unwrap()
                .destination_kind,
            story_import::ScrivenerDestinationKind::BackMatter
        );
        let mut app = WriterApp::create_project(dir.path().join("Imported"), "Matter").unwrap();
        app.import_scrivener_inventory(
            &inventory,
            &plan,
            story_import::ScrivenerImportMode::Editable,
        )
        .unwrap();
        let profiles = app.list_scrivener_edition_profiles().unwrap();
        let profile = profiles
            .iter()
            .find(|profile| profile.source_format_id == "ebook")
            .unwrap();
        assert_eq!(profile.display_name, "Ebook");
        let assembly = story_core::AssemblyId(uuid::Uuid::parse_str(&profile.assembly_id).unwrap());
        let mut profile_ir = app.compile_assembly_ir(assembly).unwrap();
        profile_ir.presentation = profile.presentation.clone();
        let profile_text = profile_ir.render_markdown().0;
        assert!(profile_text.contains("Opening Matter"));
        assert!(profile_text.contains("Retailer Back Matter"));
        assert!(!profile_text.contains("FRONTMATTERPRIVATETEST"));
        assert!(!profile_text.contains("BACKMATTERPRIVATETEST"));
        let kobo_profile = profiles
            .iter()
            .find(|profile| profile.source_format_id == "kobo")
            .unwrap();
        let kobo_assembly =
            story_core::AssemblyId(uuid::Uuid::parse_str(&kobo_profile.assembly_id).unwrap());
        let mut kobo_ir = app.compile_assembly_ir(kobo_assembly).unwrap();
        kobo_ir.presentation = kobo_profile.presentation.clone();
        let kobo_text = kobo_ir.render_markdown().0;
        assert!(!kobo_text.contains("Opening Matter"));
        assert!(!kobo_text.contains("FRONTMATTERPRIVATETEST"));
        assert!(!kobo_text.contains("Retailer Back Matter"));
        assert!(kobo_text.contains("BACKMATTERPRIVATETEST"));
        let units = app.list_content_units(false).unwrap();
        assert_eq!(units.len(), 2);
        for (title, expected) in [
            ("Opening Matter", "FRONTMATTERPRIVATETEST"),
            ("Retailer Back Matter", "BACKMATTERPRIVATETEST"),
        ] {
            let unit = units.iter().find(|unit| unit.title == title).unwrap();
            assert!(
                !unit.included,
                "alternative matter must not leak by default"
            );
            let actual = app.load_content_unit_text(unit.id).unwrap().0;
            assert!(actual.contains(expected), "imported body was: {actual:?}");
        }
        let compiled = app
            .compile_artifact(story_document::CompileFormat::Markdown, false)
            .unwrap();
        let compiled = String::from_utf8(compiled.bytes).unwrap();
        assert!(!compiled.contains("FRONTMATTERPRIVATETEST"));
        assert!(!compiled.contains("BACKMATTERPRIVATETEST"));
        let output = app
            .compile_scrivener_edition_profile(
                profile,
                story_document::CompileFormat::Markdown,
                "exports/retailer-edition.md",
                false,
            )
            .unwrap();
        let published_path = output
            .iter()
            .find(|path| path.extension().is_some_and(|extension| extension == "md"))
            .unwrap();
        let published = fs::read_to_string(published_path).unwrap();
        assert!(published.contains("Opening Matter"));
        assert!(published.contains("Retailer Back Matter"));
        assert!(!published.contains("FRONTMATTERPRIVATETEST"));
        assert!(!published.contains("BACKMATTERPRIVATETEST"));
        let artifact = app
            .compile_scrivener_edition_profile_artifact(
                profile,
                story_document::CompileFormat::Markdown,
            )
            .unwrap();
        let artifact = String::from_utf8(artifact.bytes).unwrap();
        assert!(artifact.contains("Opening Matter"));
        assert!(artifact.contains("Retailer Back Matter"));
        assert!(!artifact.contains("FRONTMATTERPRIVATETEST"));
        assert!(!artifact.contains("BACKMATTERPRIVATETEST"));
    }

    #[test]
    fn scrivener_import_respects_excluded_items_without_mutating_source() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("Source.scriv");
        for id in ["included", "excluded"] {
            fs::create_dir_all(source.join("Files/Data").join(id)).unwrap();
        }
        fs::write(
            source.join("Source.scrivx"),
            r#"<ScrivenerProject Version="2.0"><Binder>
                <BinderItem UUID="draft" Type="DraftFolder"><Title>Draft</Title><Children>
                    <BinderItem UUID="chapter" Type="Folder"><Title>Chapter</Title><Children>
                        <BinderItem UUID="included" Type="Text"><Title>Included</Title></BinderItem>
                        <BinderItem UUID="excluded" Type="Text"><Title>Excluded</Title></BinderItem>
                    </Children></BinderItem>
                </Children></BinderItem>
            </Binder></ScrivenerProject>"#,
        )
        .unwrap();
        for (id, text) in [
            ("included", "INCLUDED PROSE"),
            ("excluded", "EXCLUDED PROSE"),
        ] {
            fs::write(
                source.join("Files/Data").join(id).join("content.rtf"),
                format!(r"{{\rtf1\ansi {text}}}"),
            )
            .unwrap();
        }
        let inventory = story_import::inspect_scrivener_project(&source).unwrap();
        let mut plan = story_import::ScrivenerImportPlan::proposed(&inventory);
        plan.decisions
            .iter_mut()
            .find(|decision| decision.source_document_id == "excluded")
            .unwrap()
            .include_in_import = false;
        plan.validate_for_import(&inventory).unwrap();

        let mut app = WriterApp::create_project(dir.path().join("Imported"), "Imported").unwrap();
        let (_, imported) = app
            .import_scrivener_inventory(&inventory, &plan, story_import::ScrivenerImportMode::Both)
            .unwrap();
        assert_eq!(imported.len(), 1);
        assert_eq!(
            app.load_scene_text(imported[0]).unwrap().0,
            "INCLUDED PROSE"
        );
        assert_eq!(app.list_scenes(false).unwrap().len(), 1);
        let output = app
            .compile_artifact(story_document::CompileFormat::Markdown, false)
            .unwrap();
        let text = String::from_utf8(output.bytes).unwrap();
        assert!(text.contains("INCLUDED PROSE"));
        assert!(!text.contains("EXCLUDED PROSE"));
        assert_eq!(
            story_import::inspect_scrivener_project(&source)
                .unwrap()
                .source_fingerprint,
            inventory.source_fingerprint
        );
        drop(app);
        let reopened = WriterApp::open_project(dir.path().join("Imported")).unwrap();
        assert_eq!(reopened.list_scenes(false).unwrap().len(), 1);
        assert_eq!(
            reopened.load_scene_text(imported[0]).unwrap().0,
            "INCLUDED PROSE"
        );
    }

    #[test]
    fn scrivener_proposed_mapping_preserves_nested_text_containers_and_prose() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("Nested.scriv");
        for id in ["part", "chapter", "nested-section", "scene", "sibling"] {
            fs::create_dir_all(source.join("Files/Data").join(id)).unwrap();
        }
        fs::write(
            source.join("Nested.scrivx"),
            r#"<ScrivenerProject Version="2.0"><Binder>
                <BinderItem UUID="draft" Type="DraftFolder"><Title>Draft</Title><Children>
                    <BinderItem UUID="part" Type="Text"><Title>Part</Title><Children>
                        <BinderItem UUID="chapter" Type="Text"><Title>Chapter</Title><Children>
                            <BinderItem UUID="nested-section" Type="Folder"><Title>Interlude</Title><Children>
                                <BinderItem UUID="scene" Type="Text"><Title>Scene</Title></BinderItem>
                            </Children></BinderItem>
                        </Children></BinderItem>
                        <BinderItem UUID="sibling" Type="Text"><Title>Sibling</Title></BinderItem>
                    </Children></BinderItem>
                </Children></BinderItem>
            </Binder></ScrivenerProject>"#,
        )
        .unwrap();
        for (id, text) in [
            ("part", "PART INTRO"),
            ("chapter", "CHAPTER INTRO"),
            ("nested-section", "SECTION INTRO"),
            ("scene", "SCENE PROSE"),
            ("sibling", "SIBLING PROSE"),
        ] {
            fs::write(
                source.join("Files/Data").join(id).join("content.rtf"),
                format!(r"{{\rtf1\ansi {text}}}"),
            )
            .unwrap();
        }
        let inventory = story_import::inspect_scrivener_project(&source).unwrap();
        let mut plan = story_import::ScrivenerImportPlan::proposed(&inventory);
        plan.decisions
            .iter_mut()
            .find(|decision| decision.source_document_id == "chapter")
            .unwrap()
            .destination_kind = story_import::ScrivenerDestinationKind::Chapter;
        plan.decisions
            .iter_mut()
            .find(|decision| decision.source_document_id == "nested-section")
            .unwrap()
            .destination_kind = story_import::ScrivenerDestinationKind::Section;
        plan.decisions
            .iter_mut()
            .find(|decision| decision.source_document_id == "scene")
            .unwrap()
            .destination_kind = story_import::ScrivenerDestinationKind::Scene;
        plan.validate_for_import(&inventory).unwrap();
        let mut app = WriterApp::create_project(dir.path().join("Imported"), "Imported").unwrap();
        app.import_scrivener_inventory(&inventory, &plan, story_import::ScrivenerImportMode::Both)
            .unwrap();
        app.validate_project().unwrap();
        let output = app
            .compile_artifact(story_document::CompileFormat::Markdown, false)
            .unwrap();
        let text = String::from_utf8(output.bytes).unwrap();
        let positions = [
            "PART INTRO",
            "CHAPTER INTRO",
            "SECTION INTRO",
            "SCENE PROSE",
            "SIBLING PROSE",
        ]
        .map(|needle| {
            text.find(needle)
                .expect("all source prose must be compiled")
        });
        assert!(positions.windows(2).all(|pair| pair[0] < pair[1]));
        assert_eq!(
            story_import::inspect_scrivener_project(&source)
                .unwrap()
                .source_fingerprint,
            inventory.source_fingerprint
        );
        drop(app);
        let reopened = WriterApp::open_project(dir.path().join("Imported")).unwrap();
        reopened.validate_project().unwrap();
        let nested_section = reopened
            .list_structural_nodes()
            .unwrap()
            .into_iter()
            .find(|node| node.title == "Interlude")
            .unwrap();
        assert_eq!(
            reopened.list_scenes(false).unwrap()[0].chapter_id,
            Some(nested_section.id)
        );
    }

    #[test]
    fn scrivener_import_preserves_mixed_hierarchy_through_scene_parents() {
        use story_import::{
            ScrivenerBinderItem, ScrivenerDestinationKind as Destination, ScrivenerImportMode,
            ScrivenerImportPlan, ScrivenerProjectInventory,
        };

        let item = |id: &str, parent: Option<&str>, kind: &str, text: &str| ScrivenerBinderItem {
            source_document_id: id.into(),
            parent_source_id: parent.map(str::to_owned),
            position: 0,
            title: id.into(),
            type_code: Some(kind.into()),
            area: "manuscript".into(),
            include_in_compile: Some(true),
            section_type_id: None,
            synopsis: None,
            notes_markdown: None,
            content_markdown: Some(text.into()),
            embedded_assets: Vec::new(),
            fields: std::collections::BTreeMap::new(),
            unsupported: Vec::new(),
        };
        let inventory = ScrivenerProjectInventory {
            source_path: "synthetic nested hierarchy.scriv".into(),
            source_fingerprint: "synthetic-fingerprint".into(),
            title: "Nested import".into(),
            format_version: Some("2.0".into()),
            creator: None,
            project_metadata: std::collections::BTreeMap::new(),
            compile_settings: None,
            section_types: std::collections::BTreeMap::new(),
            level_types: std::collections::BTreeMap::new(),
            status_labels: std::collections::BTreeMap::new(),
            items: vec![
                item("root-scene", None, "Text", "ROOT SCENE PROSE"),
                item(
                    "nested-section",
                    Some("root-scene"),
                    "Folder",
                    "NESTED SECTION PROSE",
                ),
                item(
                    "nested-chapter",
                    Some("nested-section"),
                    "Folder",
                    "NESTED CHAPTER PROSE",
                ),
                item(
                    "nested-scene",
                    Some("nested-chapter"),
                    "Text",
                    "NESTED SCENE PROSE",
                ),
                item(
                    "scene-child",
                    Some("root-scene"),
                    "Text",
                    "SCENE CHILD PROSE",
                ),
            ],
            warnings: Vec::new(),
            unsupported: Vec::new(),
        };
        let mut plan = ScrivenerImportPlan::proposed(&inventory);
        for (id, kind) in [
            ("root-scene", Destination::Scene),
            ("nested-section", Destination::Section),
            ("nested-chapter", Destination::Chapter),
            ("nested-scene", Destination::Scene),
            ("scene-child", Destination::Scene),
        ] {
            plan.decisions
                .iter_mut()
                .find(|decision| decision.source_document_id == id)
                .unwrap()
                .destination_kind = kind;
        }
        plan.validate_for_import(&inventory).unwrap();

        let directory = tempfile::tempdir().unwrap();
        let project = directory.path().join("Imported Nested Hierarchy");
        let mut app = WriterApp::create_project(&project, "Imported Nested Hierarchy").unwrap();
        let (_, imported_scenes) = app
            .import_scrivener_inventory(&inventory, &plan, ScrivenerImportMode::Editable)
            .unwrap();
        assert_eq!(imported_scenes.len(), 3);
        let scene_by_source: std::collections::BTreeMap<_, _> =
            ["root-scene", "nested-scene", "scene-child"]
                .into_iter()
                .zip(imported_scenes.iter().copied())
                .collect();
        let structural = app.list_structural_nodes().unwrap();
        let nested_section = structural
            .iter()
            .find(|node| node.title == "nested-section")
            .unwrap();
        let nested_chapter = structural
            .iter()
            .find(|node| node.title == "nested-chapter")
            .unwrap();
        assert_eq!(
            nested_section.parent_scene_id,
            Some(scene_by_source["root-scene"])
        );
        assert_eq!(nested_chapter.parent_id, Some(nested_section.id));
        assert_eq!(
            app.get_scene(scene_by_source["nested-scene"])
                .unwrap()
                .chapter_id,
            Some(nested_chapter.id)
        );
        assert_eq!(
            app.get_scene(scene_by_source["scene-child"])
                .unwrap()
                .parent_scene_id,
            Some(scene_by_source["root-scene"])
        );
        let compiled = String::from_utf8(
            app.compile_artifact(story_document::CompileFormat::Markdown, false)
                .unwrap()
                .bytes,
        )
        .unwrap();
        let order = [
            "ROOT SCENE PROSE",
            "NESTED SECTION PROSE",
            "NESTED CHAPTER PROSE",
            "NESTED SCENE PROSE",
            "SCENE CHILD PROSE",
        ]
        .map(|text| compiled.find(text).expect("all imported prose compiles"));
        assert!(order.windows(2).all(|pair| pair[0] < pair[1]));
        drop(app);

        let reopened = WriterApp::open_project(&project).unwrap();
        reopened.validate_project().unwrap();
        assert_eq!(reopened.list_scenes(false).unwrap().len(), 3);
        assert_eq!(
            reopened
                .get_scene(scene_by_source["scene-child"])
                .unwrap()
                .parent_scene_id,
            Some(scene_by_source["root-scene"])
        );
        let reopened_output = String::from_utf8(
            reopened
                .compile_artifact(story_document::CompileFormat::Markdown, false)
                .unwrap()
                .bytes,
        )
        .unwrap();
        assert!(reopened_output.contains("SCENE CHILD PROSE"));
    }

    #[test]
    fn scrivener_profile_renders_sequential_chapter_numbers_from_layout_prefix() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("Numbered Chapters.scriv");
        for id in [
            "chapter-one",
            "scene-one",
            "chapter-two",
            "scene-two",
            "scene-three",
        ] {
            fs::create_dir_all(source.join("Files/Data").join(id)).unwrap();
        }
        fs::create_dir_all(source.join("Settings/Compile Formats")).unwrap();
        fs::write(
            source.join("Numbered Chapters.scrivx"),
            r#"<ScrivenerProject Version="2.0"><Binder>
              <BinderItem UUID="draft" Type="DraftFolder"><Title>Draft</Title><Children>
                <BinderItem UUID="chapter-one" Type="Folder"><Title>...</Title><SectionType>chapter-type</SectionType><Children>
                  <BinderItem UUID="scene-one" Type="Text"><Title>Event 1</Title><SectionType>scene-type</SectionType><Children/></BinderItem>
                </Children></BinderItem>
                <BinderItem UUID="chapter-two" Type="Folder"><Title>...</Title><SectionType>chapter-type</SectionType><Children>
                  <BinderItem UUID="scene-two" Type="Text"><Title>Event 2</Title><SectionType>scene-type</SectionType><Children/></BinderItem>
                  <BinderItem UUID="scene-three" Type="Text"><Title>Event 3</Title><SectionType>scene-type</SectionType><Children/></BinderItem>
                </Children></BinderItem>
              </Children></BinderItem>
            </Binder></ScrivenerProject>"#,
        )
        .unwrap();
        fs::write(
            source.join("Settings/compile.xml"),
            r#"<CompileSettings><FormatSettings><Format ID="ebook"><SectionLayouts>
              <Type ID="chapter-type">chapter-layout</Type><Type ID="scene-type">scene-layout</Type>
            </SectionLayouts></Format></FormatSettings></CompileSettings>"#,
        )
        .unwrap();
        fs::write(
            source.join("Settings/Compile Formats/ebook.scrformat"),
            r#"<CompileFormat ID="ebook"><Layouts>
              <Layout ID="chapter-layout" Name="Numbered chapter"><Include Titles="Yes" Text="Yes"/><Titles><Prefix>Chapter &lt;$t&gt;</Prefix></Titles></Layout>
              <Layout ID="scene-layout" Name="Scene boundary"><Include Titles="No" Text="Yes"/></Layout>
            </Layouts><SeparatorSettings><TextSeparators><Between Type="Custom">* * *</Between></TextSeparators></SeparatorSettings></CompileFormat>"#,
        )
        .unwrap();
        for (id, text) in [
            ("scene-one", "The blacksmith opens the forge."),
            ("scene-two", "The apprentice lifts the hammer."),
            ("scene-three", "The bell rings above the forge."),
        ] {
            fs::write(
                source.join("Files/Data").join(id).join("content.rtf"),
                format!(r"{{\rtf1\ansi {text}}}"),
            )
            .unwrap();
        }

        let inventory = story_import::inspect_scrivener_project(&source).unwrap();
        let mut plan = story_import::ScrivenerImportPlan::proposed(&inventory);
        for (id, kind) in [
            ("draft", story_import::ScrivenerDestinationKind::Section),
            (
                "chapter-one",
                story_import::ScrivenerDestinationKind::Chapter,
            ),
            (
                "chapter-two",
                story_import::ScrivenerDestinationKind::Chapter,
            ),
            ("scene-one", story_import::ScrivenerDestinationKind::Scene),
            ("scene-two", story_import::ScrivenerDestinationKind::Scene),
            ("scene-three", story_import::ScrivenerDestinationKind::Scene),
        ] {
            plan.decisions
                .iter_mut()
                .find(|decision| decision.source_document_id == id)
                .unwrap()
                .destination_kind = kind;
        }

        let mut app = WriterApp::create_project(dir.path().join("Imported"), "Numbered").unwrap();
        app.import_scrivener_inventory(
            &inventory,
            &plan,
            story_import::ScrivenerImportMode::Editable,
        )
        .unwrap();
        let profile = app
            .list_scrivener_edition_profiles()
            .unwrap()
            .into_iter()
            .find(|profile| profile.source_format_id == "ebook")
            .unwrap();
        assert_eq!(
            profile.presentation.chapter_title_template.as_deref(),
            Some("Chapter {number}")
        );
        assert_eq!(
            profile.presentation.scene_separator.as_deref(),
            Some("* * *")
        );
        assert!(!profile.warnings.iter().any(|warning| {
            warning.contains("title prefix/suffix") || warning.contains("chapter title prefixes")
        }));

        let artifact = app
            .compile_scrivener_edition_profile_artifact(
                &profile,
                story_document::CompileFormat::Markdown,
            )
            .unwrap();
        let text = String::from_utf8(artifact.bytes).unwrap();
        assert!(text.contains("## Chapter 1"));
        assert!(text.contains("## Chapter 2"));
        assert!(!text.contains("## ..."));
        assert!(!text.contains("Event 1"));
        assert!(!text.contains("Event 2"));
        assert!(!text.contains("Event 3"));
        assert!(!text.contains("<$t>"));
        assert!(text.contains("The blacksmith opens the forge."));
        assert!(text.contains("The apprentice lifts the hammer."));
        assert!(text.contains("The bell rings above the forge."));
        assert!(text.contains("* * *"));
        assert!(
            app.load_scene_text(app.list_scenes(false).unwrap()[0].scene.id)
                .unwrap()
                .0
                .contains("The blacksmith opens the forge.")
        );

        let mut profile_with_gap = profile.clone();
        let source_layout_id = uuid::Uuid::new_v4().to_string();
        profile_with_gap.warnings.push(format!(
            "selected source item using layout '{source_layout_id}' has no assignment in format '{}'",
            profile_with_gap.source_format_id,
        ));
        app.compile_scrivener_edition_profile(
            &profile_with_gap,
            story_document::CompileFormat::Markdown,
            "exports/warnings.md",
            false,
        )
        .unwrap();
        let compile_result = app.list_compile_results().unwrap().remove(0);
        assert!(
            compile_result
                .warnings
                .iter()
                .any(|warning| { warning.contains("SCR001") && warning.contains("Ebook") })
        );
        assert!(compile_result.diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "SCR001"
                && diagnostic.severity == story_document::DiagnosticSeverity::Warning
                && diagnostic.message.contains("Imported layout 'Ebook'")
                && !diagnostic.message.contains(&profile.source_format_id)
                && !diagnostic.message.contains(&source_layout_id)
                && diagnostic.message.contains("source identifier")
        }));
    }

    #[test]
    fn scrivener_profile_applies_source_exclusions_and_suppresses_only_layout_body() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("Profile Layout.scriv");
        for id in ["shown-scene", "excluded-scene"] {
            fs::create_dir_all(source.join("Files/Data").join(id)).unwrap();
        }
        fs::create_dir_all(source.join("Settings/Compile Formats")).unwrap();
        fs::write(
            source.join("Profile Layout.scrivx"),
            r#"<ScrivenerProject Version="2.0"><Binder>
              <BinderItem UUID="draft" Type="DraftFolder"><Title>Draft</Title><Children>
                <BinderItem UUID="shown-scene" Type="Text"><Title>Opening</Title><IncludeInCompile>Yes</IncludeInCompile><Children/></BinderItem>
                <BinderItem UUID="excluded-scene" Type="Text"><Title>Removed Scene</Title><IncludeInCompile>No</IncludeInCompile><Children/></BinderItem>
              </Children></BinderItem>
            </Binder><LevelTypes><Files><Type>scene-layout-type</Type></Files></LevelTypes></ScrivenerProject>"#,
        )
        .unwrap();
        fs::write(
            source.join("Settings/compile.xml"),
            r#"<CompileSettings><FormatSettings><Format ID="ebook"><SectionLayouts>
              <Type ID="scene-layout-type">scene-layout</Type>
            </SectionLayouts></Format></FormatSettings></CompileSettings>"#,
        )
        .unwrap();
        fs::write(
            source.join("Settings/Compile Formats/ebook.scrformat"),
            r#"<CompileFormat ID="ebook"><Layouts><Layout ID="scene-layout" Name="Heading only"><Include Titles="Yes" Text="No"/></Layout></Layouts></CompileFormat>"#,
        )
        .unwrap();
        fs::write(
            source.join("Files/Data/shown-scene/content.rtf"),
            r"{\rtf1\ansi PROFILEBODYMUSTBEHIDDEN}",
        )
        .unwrap();
        fs::write(
            source.join("Files/Data/excluded-scene/content.rtf"),
            r"{\rtf1\ansi SOURCEEXCLUDEDPROSE}",
        )
        .unwrap();

        let inventory = story_import::inspect_scrivener_project(&source).unwrap();
        assert_eq!(
            inventory
                .items
                .iter()
                .find(|item| item.source_document_id == "shown-scene")
                .unwrap()
                .section_type_id
                .as_deref(),
            None
        );
        assert_eq!(
            inventory.effective_section_type_id(
                inventory
                    .items
                    .iter()
                    .find(|item| item.source_document_id == "shown-scene")
                    .unwrap()
            ),
            Some("scene-layout-type")
        );
        assert_eq!(
            inventory.compile_settings.as_ref().unwrap().formats[0]
                .section_layouts
                .get("scene-layout-type")
                .map(String::as_str),
            Some("scene-layout")
        );
        assert_eq!(
            inventory.compile_settings.as_ref().unwrap().formats[0]
                .layouts
                .get("scene-layout")
                .and_then(|layout| layout.include_text),
            Some(false)
        );
        let mut plan = story_import::ScrivenerImportPlan::proposed(&inventory);
        for (id, kind) in [
            ("draft", story_import::ScrivenerDestinationKind::Chapter),
            ("shown-scene", story_import::ScrivenerDestinationKind::Scene),
            (
                "excluded-scene",
                story_import::ScrivenerDestinationKind::Scene,
            ),
        ] {
            plan.decisions
                .iter_mut()
                .find(|decision| decision.source_document_id == id)
                .unwrap()
                .destination_kind = kind;
        }
        let mut app =
            WriterApp::create_project(dir.path().join("Imported"), "Profile test").unwrap();
        app.import_scrivener_inventory(
            &inventory,
            &plan,
            story_import::ScrivenerImportMode::Editable,
        )
        .unwrap();

        let scenes = app.list_scenes(false).unwrap();
        let shown = scenes
            .iter()
            .find(|scene| scene.scene.title == "Opening")
            .unwrap()
            .scene
            .id;
        let excluded = scenes
            .iter()
            .find(|scene| scene.scene.title == "Removed Scene")
            .unwrap()
            .scene
            .id;
        assert!(app.scene_is_included(shown).unwrap());
        assert!(!app.scene_is_included(excluded).unwrap());
        assert!(
            app.load_scene_text(shown)
                .unwrap()
                .0
                .contains("PROFILEBODYMUSTBEHIDDEN")
        );
        assert!(
            app.load_scene_text(excluded)
                .unwrap()
                .0
                .contains("SOURCEEXCLUDEDPROSE")
        );

        let profile = app
            .list_scrivener_edition_profiles()
            .unwrap()
            .into_iter()
            .find(|profile| profile.source_format_id == "ebook")
            .unwrap();
        let ir = app
            .compile_assembly_ir(story_core::AssemblyId(
                uuid::Uuid::parse_str(&profile.assembly_id).unwrap(),
            ))
            .unwrap();
        let mut ir = ir;
        ir.presentation = profile.presentation.clone();
        assert_eq!(
            ir.units.len(),
            1,
            "source-excluded document stays out of the assembly"
        );
        assert!(ir.presentation.include_scene_titles);
        assert_eq!(ir.presentation.suppress_body_unit_ids.len(), 1);
        let (compiled, source_map) = ir.render_markdown();
        assert!(
            compiled.contains("Opening"),
            "configured heading remains visible"
        );
        assert!(!compiled.contains("PROFILEBODYMUSTBEHIDDEN"));
        assert!(!compiled.contains("SOURCEEXCLUDEDPROSE"));
        assert!(
            source_map.is_empty(),
            "suppressed prose has no output source range"
        );
        let artifact = app
            .compile_scrivener_edition_profile_artifact(
                &profile,
                story_document::CompileFormat::Markdown,
            )
            .unwrap();
        let artifact_text = String::from_utf8(artifact.bytes).unwrap();
        assert!(artifact_text.contains("Opening"));
        assert!(!artifact_text.contains("PROFILEBODYMUSTBEHIDDEN"));
        assert!(!artifact_text.contains("SOURCEEXCLUDEDPROSE"));

        let ordinary = app
            .compile_artifact(story_document::CompileFormat::Markdown, false)
            .unwrap();
        let ordinary = String::from_utf8(ordinary.bytes).unwrap();
        assert!(ordinary.contains("PROFILEBODYMUSTBEHIDDEN"));
        assert!(!ordinary.contains("SOURCEEXCLUDEDPROSE"));
    }

    #[test]
    fn scrivener_profile_cli_output_resolves_from_a_relative_project_path() {
        let working_directory = std::env::current_dir().unwrap();
        let dir = tempfile::tempdir_in(&working_directory).unwrap();
        let relative_temp = dir.path().strip_prefix(&working_directory).unwrap();
        let project_path = relative_temp.join("Relative Profile Project");
        assert!(!project_path.is_absolute());
        let mut app = WriterApp::create_project(&project_path, "Relative Profile").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let scene = app.create_scene(chapter, "Opening", 0).unwrap();
        let (_, expected_hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(
            scene,
            Some(&expected_hash),
            "Relative project paths compile safely.",
        )
        .unwrap();
        let assembly = app.create_assembly("Relative path edition").unwrap();
        app.add_assembly_scene(assembly, scene, 0).unwrap();
        let profile = ScrivenerEditionProfile {
            version: 1,
            source_format_id: "synthetic-format".into(),
            display_name: "Synthetic format".into(),
            assembly_id: assembly.to_string(),
            presentation: story_document::CompilePresentation::default(),
            warnings: Vec::new(),
        };

        let outputs = app
            .compile_scrivener_edition_profile(
                &profile,
                story_document::CompileFormat::Markdown,
                "exports/profile-test.md",
                false,
            )
            .unwrap();
        let compiled_path = outputs
            .iter()
            .find(|path| path.extension().is_some_and(|extension| extension == "md"))
            .unwrap();
        assert!(compiled_path.is_absolute());
        assert_eq!(
            compiled_path,
            &project_path
                .canonicalize()
                .unwrap()
                .join("exports/profile-test.md")
        );
        let compiled = fs::read_to_string(compiled_path).unwrap();
        assert!(compiled.contains("Relative project paths compile safely."));
    }

    #[test]
    fn editorial_merge_saves_disjoint_changes_and_preserves_conflicts() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(dir.path().join("Novel"), "Novel").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let scene = app.create_scene(chapter, "Scene", 0).unwrap();
        let base = "One.\nTwo.\nThree.\n";
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), "One.\nTwo local.\nThree.\n")
            .unwrap();
        let merged = app
            .merge_review_text(scene, base, "One.\nTwo.\nThree external.\n")
            .unwrap();
        assert_eq!(
            merged.merged_text.as_deref(),
            Some("One.\nTwo local.\nThree external.\n")
        );
        let conflict = app
            .merge_review_text(scene, base, "One.\nTwo reviewed.\nThree.\n")
            .unwrap();
        assert!(conflict.merged_text.is_none());
        assert_eq!(
            app.load_scene_text(scene).unwrap().0,
            "One.\nTwo local.\nThree external.\n"
        );
        let resolved = app
            .resolve_review_text(
                scene,
                base,
                "One.\nTwo reviewed.\nThree.\n",
                &[story_import::MergeConflictChoice::External],
            )
            .unwrap();
        assert_eq!(resolved, "One.\nTwo reviewed.\nThree.\n");
    }

    #[test]
    fn docx_revision_disposition_merges_without_modifying_the_review_file() {
        use std::io::Write;
        let dir = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(dir.path().join("Novel"), "Novel").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let scene = app.create_scene(chapter, "Scene", 0).unwrap();
        let base = "The old door.\n";
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), base).unwrap();
        let docx = dir.path().join("review.docx");
        let file = std::fs::File::create(&docx).unwrap();
        let mut archive = zip::ZipWriter::new(file);
        archive
            .start_file("word/document.xml", zip::write::FileOptions::default())
            .unwrap();
        archive
            .write_all(b"<w:document><w:body><w:p><w:r><w:t>The </w:t></w:r><w:del w:id=\"1\"><w:r><w:delText>old</w:delText></w:r></w:del><w:ins w:id=\"2\"><w:r><w:t>new</w:t></w:r></w:ins><w:r><w:t> door.</w:t></w:r></w:p></w:body></w:document>")
            .unwrap();
        archive.finish().unwrap();
        let source = std::fs::read(&docx).unwrap();

        let merged = app.merge_docx_review(scene, base, &docx, true).unwrap();
        assert_eq!(merged.merged_text.as_deref(), Some("The new door."));
        assert_eq!(app.load_scene_text(scene).unwrap().0, "The new door.");
        assert_eq!(std::fs::read(&docx).unwrap(), source);
    }

    #[test]
    fn diagnostics_config_is_project_local_typed_and_used_by_application() {
        let directory = tempfile::tempdir().unwrap();
        let project = directory.path().join("Novel");
        let app = WriterApp::create_project(&project, "Novel").unwrap();
        let config_path = app.write_default_proofreading_config().unwrap();
        assert!(config_path.starts_with(&project));
        let drafting = std::fs::read_to_string(&config_path).unwrap();
        assert!(drafting.contains("severity = \"information\""));
        assert!(app.write_default_proofreading_config().is_err());
        let mut updated = app.proofreading_config().unwrap();
        updated
            .grammar
            .excluded_terms
            .insert("writer's name".into());
        app.save_proofreading_config(&updated).unwrap();
        assert_eq!(app.proofreading_config().unwrap(), updated);
        let mut invalid = updated.clone();
        invalid.grammar.categories.insert(
            "Unknown".into(),
            story_analysis::GrammarCategorySetting {
                enabled: true,
                severity: "warning".into(),
            },
        );
        assert!(app.save_proofreading_config(&invalid).is_err());
        let default_findings = app.proofread_text("Mara was followed.").unwrap();
        assert!(default_findings.is_empty());
        std::fs::write(
            &config_path,
            "version=1\n[[rules]]\nid='passive'\nenabled=true\nkind='regex'\npattern='\\bwas\\s+\\w+ed\\b'\nseverity='warning'\nmessage='Review passive phrasing'\n",
        ).unwrap();
        let configured = app.proofread_text("Mara was followed.").unwrap();
        assert_eq!(configured.len(), 1);
        assert_eq!(configured[0].category, "passive");
        assert!(configured[0].byte_range.end <= "Mara was followed.".len());

        let copyedit_project = directory.path().join("Copyedit");
        let copyedit = WriterApp::create_project(&copyedit_project, "Copyedit").unwrap();
        let copyedit_path = copyedit
            .write_proofreading_config(story_analysis::ProofreadingPreset::Copyedit)
            .unwrap();
        let copyedit_source = std::fs::read_to_string(copyedit_path).unwrap();
        assert!(copyedit_source.contains("severity = \"warning\""));
        assert_eq!(
            copyedit.proofread_text("Mara  followed !").unwrap().len(),
            2
        );
    }

    #[test]
    fn optional_processing_transclusion_expands_a_derived_compile_view() {
        let dir = tempfile::tempdir().unwrap();
        let project_path = dir.path().join("Novel");
        let mut app = WriterApp::create_project(&project_path, "Novel").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let source = app.create_scene(chapter, "Source", 0).unwrap();
        let target = app.create_scene(chapter, "Target", 1).unwrap();
        let (_, source_hash) = app.load_scene_text(source).unwrap();
        app.save_scene_text(source, Some(&source_hash), "Source passage.")
            .unwrap();
        let (_, target_hash) = app.load_scene_text(target).unwrap();
        app.save_scene_text(target, Some(&target_hash), "Included passage.")
            .unwrap();
        app.create_story_link(&StoryLink {
            id: LinkId::new(),
            source: EntityRef::Scene(source),
            source_anchor: None,
            target: EntityRef::Scene(target),
            target_anchor: None,
            kind: LinkKind::Transcludes,
            label: String::new(),
        })
        .unwrap();
        let research = app
            .create_research_item(
                "Background document",
                "Document body included in the compilation.",
                "text/markdown",
                None,
                None,
            )
            .unwrap();
        app.create_story_link(&StoryLink {
            id: LinkId::new(),
            source: EntityRef::Scene(target),
            source_anchor: None,
            target: EntityRef::Research(research),
            target_anchor: None,
            kind: LinkKind::Includes,
            label: "appendix excerpt".into(),
        })
        .unwrap();
        let source_bytes = b"Reference body is read-only.".to_vec();
        let reference = story_reading::ReferenceDocument {
            title: "Imported reference".into(),
            media_type: "text/plain".into(),
            sha256: format!("{:x}", Sha256::digest(&source_bytes)),
            extracted_text: "Reference body is read-only.".into(),
            source_bytes,
            language_code: None,
            original_source: None,
        };
        let reading = app
            .import_reading_document(&reference, "fixture:read-only")
            .unwrap();
        app.create_story_link(&StoryLink {
            id: LinkId::new(),
            source: EntityRef::Scene(target),
            source_anchor: None,
            target: EntityRef::Reading(reading),
            target_anchor: None,
            kind: LinkKind::Includes,
            label: "quoted source".into(),
        })
        .unwrap();

        app.run_processing().unwrap();
        let ordinary = fs::read_to_string(project_path.join("exports/compiled.md")).unwrap();
        assert_eq!(ordinary.matches("Included passage.").count(), 1);

        let reports = app.run_processing_with_transclusions().unwrap();
        assert!(reports[0].message.contains("inclusions expanded"));
        let expanded = fs::read_to_string(project_path.join("exports/compiled.md")).unwrap();
        assert_eq!(expanded.matches("Included passage.").count(), 2);
        assert!(expanded.contains("Source passage.\n\n---\n\nIncluded passage."));
        assert!(expanded.contains("Document body included in the compilation."));
        assert!(expanded.contains("Reference body is read-only."));
        let reading_record = app.get_reading_document(reading).unwrap();
        assert_eq!(
            fs::read(project_path.join(reading_record.relative_path)).unwrap(),
            reference.source_bytes
        );
        assert_eq!(app.load_scene_text(source).unwrap().0, "Source passage.");
        assert_eq!(app.load_scene_text(target).unwrap().0, "Included passage.");
    }

    #[test]
    fn analytics_reads_relationships_without_mutating_story_data() {
        let d = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(d.path().join("Novel"), "Novel").unwrap();
        let section = app.create_section("Part One", 0).unwrap();
        let chapter = app.create_chapter(Some(section), "One", 0).unwrap();
        let first = app.create_scene(chapter, "First", 0).unwrap();
        let _second = app.create_scene(chapter, "Second", 1).unwrap();
        let character = app.create_character("Mara").unwrap();
        app.link_character(first, character, ParticipationRole::Pov)
            .unwrap();
        let plot = app.create_plotline("A thread").unwrap();
        app.set_scene_plotlines(
            first,
            &[ScenePlotline {
                plotline_id: plot,
                role: "primary".into(),
                share_basis_points: None,
            }],
            WordAttributionPolicy::Overlap,
        )
        .unwrap();
        let location = app.create_location("Harbor").unwrap();
        let mut scene_metadata = app.get_scene(first).unwrap().scene;
        scene_metadata.start_location = Some(location);
        app.update_scene_metadata(&scene_metadata).unwrap();
        let event = app.add_event("The signal", "day 1").unwrap();
        app.link_event(first, event, "depicts").unwrap();
        let before = app
            .list_scenes(false)
            .unwrap()
            .iter()
            .map(|s| s.scene.id)
            .collect::<Vec<_>>();
        let data = app.analytics_dataset().unwrap();
        let after = app
            .list_scenes(false)
            .unwrap()
            .iter()
            .map(|s| s.scene.id)
            .collect::<Vec<_>>();
        assert_eq!(before, after);
        assert_eq!(data[0].characters[0].name, "Mara");
        assert_eq!(data[0].plotlines[0].name, "A thread");
        assert_eq!(data[0].locations[0].name, "Harbor");
        assert_eq!(data[0].events[0].name, "The signal");
        assert_eq!(
            data[0].structural_path,
            vec![section.to_string(), chapter.to_string()]
        );
    }

    #[test]
    fn portable_analysis_report_definitions_save_list_and_reopen_with_project() {
        let directory = tempfile::tempdir().unwrap();
        let project = directory.path().join("Novel");
        let mut app = WriterApp::create_project(&project, "Novel").unwrap();
        let section = app.create_section("Part One", 0).unwrap();
        app.create_chapter(Some(section), "Chapter One", 0).unwrap();
        let definition = story_analysis::report_builder::ReportDefinition {
            version: 1,
            name: "Words by Plotline".into(),
            group_by: story_analysis::report_builder::ReportDimension::Plotline,
            cross_tab_by: Some(story_analysis::report_builder::ReportDimension::Character),
            scope_node_id: Some(section.to_string()),
            publication_profile_name: None,
            measure: story_analysis::report_builder::ReportMeasure::ActualWords,
            filters: Vec::new(),
        };
        let path = app.save_analysis_report_definition(&definition).unwrap();
        assert!(path.ends_with(".writers-ide/reports/words-by-plotline.toml"));
        assert_eq!(
            app.load_analysis_report_definition("Words by Plotline")
                .unwrap(),
            Some(definition.clone())
        );
        assert_eq!(
            app.list_analysis_report_definitions().unwrap(),
            vec![definition.clone()]
        );
        drop(app);

        let reopened = WriterApp::open_project(&project).unwrap();
        assert_eq!(
            reopened.list_analysis_report_definitions().unwrap(),
            vec![definition]
        );
        assert_eq!(
            reopened
                .load_analysis_report_definition("../outside")
                .unwrap(),
            None,
            "unsafe path text remains inside the managed report namespace"
        );
    }

    #[test]
    fn analysis_publication_scope_matches_canonical_and_assembly_inclusion() {
        let directory = tempfile::tempdir().unwrap();
        let project = directory.path().join("Profile Scoped Reports");
        let mut app = WriterApp::create_project(&project, "Profile Scoped Reports").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let included = app
            .create_scene(chapter, "Included canonically", 0)
            .unwrap();
        let excluded = app
            .create_scene(chapter, "Excluded canonically", 1)
            .unwrap();
        app.set_scene_included(excluded, false).unwrap();

        let canonical = story_document::EditionRecipe {
            version: 1,
            name: "Canonical EPUB".into(),
            format: story_document::CompileFormat::Epub,
            assembly_id: None,
            output: "exports/compile/canonical/book.epub".into(),
            metadata_title: None,
            metadata_author: None,
            cover_image: None,
            design: story_document::BookDesign::TradePaperback,
            expand_transclusions: false,
            spellcheck: false,
            language: None,
            dictionary: None,
            spelling_engine: story_document::SpellcheckEngine::default(),
            diagnostics: story_document::DiagnosticPolicy::default(),
            presentation: story_document::CompilePresentation::default(),
        };
        app.create_compile_configuration("canonical", &canonical)
            .unwrap();
        assert_eq!(
            app.analytics_scene_ids_for_publication_profile("canonical")
                .unwrap(),
            [included.to_string()].into_iter().collect()
        );

        let assembly = app.create_assembly("Selected scenes").unwrap();
        let first = app.add_assembly_scene(assembly, excluded, 0).unwrap();
        let second = app.add_assembly_scene(assembly, included, 1).unwrap();
        app.set_assembly_item_included(first, false).unwrap();
        let mut alternate = canonical;
        alternate.name = "Alternate EPUB".into();
        alternate.assembly_id = Some(assembly.to_string());
        alternate.output = "exports/compile/alternate/book.epub".into();
        app.create_compile_configuration("alternate", &alternate)
            .unwrap();
        assert_eq!(
            app.analytics_scene_ids_for_publication_profile("alternate")
                .unwrap(),
            [included.to_string()].into_iter().collect()
        );
        app.set_assembly_item_included(second, false).unwrap();
        assert!(
            app.analytics_scene_ids_for_publication_profile("alternate")
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn saved_analysis_report_can_be_edited_renamed_and_deleted_safely() {
        let directory = tempfile::tempdir().unwrap();
        let project = directory.path().join("Novel");
        let app = WriterApp::create_project(&project, "Novel").unwrap();
        let original = story_analysis::report_builder::ReportDefinition {
            version: 1,
            name: "Words by Plotline".into(),
            group_by: story_analysis::report_builder::ReportDimension::Plotline,
            cross_tab_by: None,
            scope_node_id: None,
            publication_profile_name: None,
            measure: story_analysis::report_builder::ReportMeasure::ActualWords,
            filters: Vec::new(),
        };
        app.save_analysis_report_definition(&original).unwrap();
        let edited = story_analysis::report_builder::ReportDefinition {
            version: 1,
            name: "Chapter Word Budget".into(),
            group_by: story_analysis::report_builder::ReportDimension::Character,
            cross_tab_by: None,
            scope_node_id: None,
            publication_profile_name: None,
            measure: story_analysis::report_builder::ReportMeasure::PlannedWords,
            filters: Vec::new(),
        };
        let renamed = app
            .update_analysis_report_definition(&original.name, &edited)
            .unwrap();
        assert!(renamed.ends_with("chapter-word-budget.toml"));
        assert_eq!(
            app.load_analysis_report_definition(&original.name).unwrap(),
            None
        );
        assert_eq!(
            app.load_analysis_report_definition(&edited.name).unwrap(),
            Some(edited.clone())
        );

        app.delete_analysis_report_definition(&edited.name).unwrap();
        assert!(app.list_analysis_report_definitions().unwrap().is_empty());
    }

    #[test]
    fn saved_analysis_report_rename_refuses_existing_destination_and_symlinks() {
        let directory = tempfile::tempdir().unwrap();
        let project = directory.path().join("Novel");
        let app = WriterApp::create_project(&project, "Novel").unwrap();
        let make = |name: &str| story_analysis::report_builder::ReportDefinition {
            version: 1,
            name: name.into(),
            group_by: story_analysis::report_builder::ReportDimension::Plotline,
            cross_tab_by: None,
            scope_node_id: None,
            publication_profile_name: None,
            measure: story_analysis::report_builder::ReportMeasure::SceneCount,
            filters: Vec::new(),
        };
        let first = make("First report");
        let second = make("Second report");
        app.save_analysis_report_definition(&first).unwrap();
        app.save_analysis_report_definition(&second).unwrap();
        assert!(
            app.update_analysis_report_definition(&first.name, &make("Second report"))
                .is_err()
        );
        assert_eq!(
            app.load_analysis_report_definition(&first.name).unwrap(),
            Some(first)
        );

        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            let report_directory = project.join(".writers-ide/reports");
            let symlink_name = report_directory.join("linked-report.toml");
            symlink(directory.path().join("outside.toml"), &symlink_name).unwrap();
            assert!(
                app.delete_analysis_report_definition("Linked report")
                    .is_err()
            );
            assert!(
                symlink_name
                    .symlink_metadata()
                    .unwrap()
                    .file_type()
                    .is_symlink()
            );
        }
    }

    #[test]
    fn location_incompatibility_rules_are_persisted_and_evaluated_read_only() {
        let directory = tempfile::tempdir().unwrap();
        let project = directory.path().join("Novel");
        let mut app = WriterApp::create_project(&project, "Novel").unwrap();
        let chapter = app.create_chapter(None, "One", 0).unwrap();
        let first = app.create_scene(chapter, "At the bridge", 0).unwrap();
        let second = app.create_scene(chapter, "In the vault", 1).unwrap();
        let character = app.create_character("Mara").unwrap();
        app.link_character(first, character, ParticipationRole::Major)
            .unwrap();
        app.link_character(second, character, ParticipationRole::Major)
            .unwrap();
        let bridge = app.create_location("Bridge").unwrap();
        let vault = app.create_location("Vault").unwrap();
        for (scene_id, location, start, end) in [(first, bridge, 0, 10), (second, vault, 5, 15)] {
            let mut scene = app.get_scene(scene_id).unwrap().scene;
            scene.start_location = Some(location);
            scene.start_time = StoryTime::exact(start);
            scene.end_time = StoryTime::exact(end);
            app.update_scene_metadata(&scene).unwrap();
        }
        let rule = LocationIncompatibilityRule {
            id: ContinuityRuleId::new(),
            first_location: bridge,
            second_location: vault,
            description: "Mara cannot be at both locations at once".into(),
            enabled: true,
        };
        app.add_location_incompatibility_rule(&rule).unwrap();
        assert_eq!(
            app.inspect_location_incompatibilities().unwrap()[0].status,
            story_analysis::LocationRuleFindingStatus::DefiniteConflict
        );
        let mut disabled = rule.clone();
        disabled.enabled = false;
        app.update_location_incompatibility_rule(&disabled).unwrap();
        assert!(app.inspect_location_incompatibilities().unwrap().is_empty());
        app.update_location_incompatibility_rule(&rule).unwrap();
        drop(app);
        let reopened = WriterApp::open_project(project).unwrap();
        let reopened_rules = reopened.list_location_incompatibility_rules().unwrap();
        assert_eq!(reopened_rules.len(), 1);
        assert_eq!(reopened_rules[0].id, rule.id);
        assert!(
            (reopened_rules[0].first_location == bridge
                && reopened_rules[0].second_location == vault)
                || (reopened_rules[0].first_location == vault
                    && reopened_rules[0].second_location == bridge)
        );
        assert_eq!(
            reopened.inspect_location_incompatibilities().unwrap().len(),
            1
        );
    }

    #[test]
    fn extracted_claims_require_current_exact_evidence_before_authoritative_promotion() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(dir.path().join("Novel"), "Novel").unwrap();
        let chapter = app.create_chapter(None, "One", 0).unwrap();
        let scene = app.create_scene(chapter, "Discovery", 0).unwrap();
        let source = "Mara knows the ward opens at dawn.";
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), source).unwrap();
        let proposal = story_ollama::attach_provenance(
            "scene",
            &scene.to_string(),
            source,
            "fixture-model",
            story_ollama::ExtractionResult {
                claims: vec![story_ollama::CandidateClaim {
                    kind: "character_knowledge".into(),
                    name: "Mara".into(),
                    claim: "Mara knows the ward opens at dawn.".into(),
                    evidence_quote: "Mara knows the ward opens at dawn.".into(),
                    approximate_story_time: Some("day 1 morning".into()),
                }],
            },
        );
        let mut invalid_evidence = proposal.clone();
        invalid_evidence.claims[0].evidence_start_byte = Some(1);
        assert!(app.approve_extraction_claim(&invalid_evidence, 0).is_err());
        let id = app.approve_extraction_claim(&proposal, 0).unwrap();
        assert_eq!(app.approve_extraction_claim(&proposal, 0).unwrap(), id);
        let approved = app.list_approved_knowledge_claims().unwrap();
        assert_eq!(approved.len(), 1);
        assert_eq!(approved[0].id, id);
        assert_eq!(
            approved[0].evidence_quote,
            "Mara knows the ward opens at dawn."
        );
        assert_eq!(approved[0].source_id, scene.to_string());
        assert_eq!(approved[0].model, "fixture-model");
        assert!(
            app.search_project("character_knowledge dawn", 20)
                .unwrap()
                .iter()
                .any(|hit| hit.entity_kind == "knowledge_claim" && hit.entity_id == id.to_string())
        );

        let (_, latest_hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&latest_hash), "Mara learned this yesterday.")
            .unwrap();
        assert!(app.approve_extraction_claim(&proposal, 0).is_err());
        assert_eq!(app.list_approved_knowledge_claims().unwrap().len(), 1);

        let reading_path = dir.path().join("reference.txt");
        std::fs::write(&reading_path, "The bell sounds at noon.").unwrap();
        let reference = story_reading::import_reference(&reading_path).unwrap();
        let reading_id = app
            .import_reading_document(&reference, reading_path.to_str().unwrap())
            .unwrap();
        let reading_proposal = story_ollama::attach_provenance(
            "reading",
            &reading_id.to_string(),
            &reference.extracted_text,
            "fixture-model",
            story_ollama::ExtractionResult {
                claims: vec![story_ollama::CandidateClaim {
                    kind: "event".into(),
                    name: "Noon bell".into(),
                    claim: "A bell sounds at noon.".into(),
                    evidence_quote: "The bell sounds at noon.".into(),
                    approximate_story_time: Some("noon".into()),
                }],
            },
        );
        let reading_claim = app.approve_extraction_claim(&reading_proposal, 0).unwrap();
        assert!(
            app.list_approved_knowledge_claims()
                .unwrap()
                .iter()
                .any(|record| record.id == reading_claim && record.source_kind == "reading")
        );
        assert_eq!(
            std::fs::read(&reading_path).unwrap(),
            reference.source_bytes
        );
        drop(app);
        let app = WriterApp::open_project(dir.path().join("Novel")).unwrap();
        let persisted = app.list_approved_knowledge_claims().unwrap();
        assert_eq!(persisted.len(), 2);
        assert_eq!(persisted[1].source_kind, "reading");
    }

    #[test]
    fn provisional_claims_can_be_reviewed_and_dismissed_without_losing_evidence() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(dir.path().join("Novel"), "Novel").unwrap();
        let chapter = app.create_chapter(None, "One", 0).unwrap();
        let scene = app.create_scene(chapter, "Discovery", 0).unwrap();
        let source = "Mara found the silver key.";
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), source).unwrap();
        let mut proposal = story_ollama::attach_provenance(
            "scene",
            &scene.to_string(),
            source,
            "fixture-model",
            story_ollama::ExtractionResult {
                claims: vec![story_ollama::CandidateClaim {
                    kind: "object".into(),
                    name: "Silver key".into(),
                    claim: "Mara found the key.".into(),
                    evidence_quote: "Mara found the silver key.".into(),
                    approximate_story_time: None,
                }],
            },
        );
        let filename = "review.json";
        let path = app
            .save_extraction_proposal(filename, &serde_json::to_vec(&proposal).unwrap())
            .unwrap();
        let (original, fingerprint) = app.load_extraction_proposal_file(&path).unwrap();
        let review: story_ollama::ProvisionalExtraction =
            serde_json::from_slice(&original).unwrap();
        assert!(!review.claims[0].approved);
        assert!(!review.claims[0].dismissed);
        assert!(review.claims[0].evidence_start_byte.is_some());

        app.dismiss_extraction_claim(&mut proposal, 0).unwrap();
        assert!(proposal.claims[0].dismissed);
        app.update_extraction_proposal_file(
            &path,
            &fingerprint,
            &serde_json::to_vec(&proposal).unwrap(),
        )
        .unwrap();
        let (updated, _) = app.load_extraction_proposal_file(&path).unwrap();
        let persisted: story_ollama::ProvisionalExtraction =
            serde_json::from_slice(&updated).unwrap();
        assert!(persisted.claims[0].dismissed);
        assert_eq!(
            persisted.claims[0].claim.evidence_quote,
            "Mara found the silver key."
        );
        assert_eq!(app.load_scene_text(scene).unwrap().0, source);
        assert!(app.approve_extraction_claim(&persisted, 0).is_err());
        assert!(
            app.list_extraction_proposal_files()
                .unwrap()
                .contains(&path)
        );

        proposal.claims[0].approved = true;
        assert!(app.dismiss_extraction_claim(&mut proposal, 0).is_err());
    }

    #[test]
    fn character_profile_use_cases_validate_and_persist_fields_and_aliases() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(dir.path().join("Novel"), "Novel").unwrap();
        let id = app.create_character("Mara Venn").unwrap();
        app.set_character_field(id, "preferred_name", "Mara")
            .unwrap();
        app.set_character_field(id, "goals", "Find the atlas")
            .unwrap();
        let plotline = app.create_plotline("The Missing Atlas").unwrap();
        app.set_character_field(id, "role", "Walk-on").unwrap();
        app.set_character_field(id, "primary_plotline_id", "The Missing Atlas")
            .unwrap();
        app.add_character_alias(id, "The Cartographer").unwrap();
        assert!(app.add_character_alias(id, "the cartographer").is_err());
        app.set_character_aliases(
            id,
            &["  The Cartographer  ".into(), "Mapmaker".into(), "".into()],
        )
        .unwrap();
        assert!(
            app.set_character_aliases(id, &["Mara".into(), " mara ".into()])
                .is_err()
        );
        app.remove_character_alias(id, "THE CARTOGRAPHER").unwrap();
        assert!(app.remove_character_alias(id, "unknown").is_err());
        assert!(app.set_character_field(id, "unknown", "value").is_err());
        let character = app.get_character(id).unwrap();
        assert_eq!(character.preferred_name, "Mara");
        assert_eq!(character.goals, "Find the atlas");
        assert_eq!(character.role, "walk_on");
        assert_eq!(character.primary_plotline_id, Some(plotline));
        assert_eq!(character.aliases, vec!["Mapmaker"]);
        drop(app);
        let app = WriterApp::open_project(dir.path().join("Novel")).unwrap();
        assert_eq!(app.get_character(id).unwrap(), character);
    }

    #[test]
    fn plugin_character_batch_is_atomic_and_has_one_guarded_undo_redo() {
        let directory = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
        let character = |name: &str| Character {
            id: CharacterId::new(),
            full_name: name.into(),
            preferred_name: name.into(),
            aliases: Vec::new(),
            description: String::new(),
            background: String::new(),
            goals: String::new(),
            motivations: String::new(),
            secrets: String::new(),
            internal_conflict: String::new(),
            external_conflict: String::new(),
            status: "active".into(),
            role: "supporting".into(),
            public_mask: String::new(),
            vulnerability: String::new(),
            moral_boundary: String::new(),
            notes: String::new(),
            primary_plotline_id: None,
        };
        let first = character("Mara Venn");
        let second = character("Ivo Sorn");

        let invalid = Character {
            id: first.id,
            full_name: "Duplicate identity".into(),
            ..character("Duplicate identity")
        };
        assert!(
            app.create_character_records_from_plugin(&[first.clone(), invalid])
                .is_err()
        );
        assert!(app.list_characters().unwrap().is_empty());
        assert!(!app.can_undo_plugin_character_creation());

        let ids = app
            .create_character_records_from_plugin(&[first.clone(), second.clone()])
            .unwrap();
        assert_eq!(ids, vec![first.id, second.id]);
        assert_eq!(app.list_characters().unwrap().len(), 2);
        assert_eq!(
            app.undo_plugin_character_creation().unwrap(),
            Some(first.id)
        );
        assert!(app.get_character(first.id).is_err());
        assert!(app.get_character(second.id).is_err());
        assert!(app.can_redo_plugin_character_creation());
        assert_eq!(
            app.redo_plugin_character_creation().unwrap(),
            Some(first.id)
        );
        assert_eq!(app.get_character(first.id).unwrap(), first);
        assert_eq!(app.get_character(second.id).unwrap(), second);
    }

    #[test]
    fn external_character_service_creation_supports_conflict_checked_undo_and_redo() {
        let directory = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
        let faction = CustomFieldDefinition {
            id: FieldId::new(),
            name: "Faction".into(),
            field_type: FieldType::Enum,
            required: false,
            default_value: Some(FieldValue::Enum("Unassigned".into())),
            enum_values: vec!["Unassigned".into(), "Harbour Office".into()],
            reference_kind: None,
        };
        app.define_custom_field_for_owners(&faction, &[CustomFieldOwnerKind::Character])
            .unwrap();
        let character = Character {
            id: CharacterId::new(),
            full_name: "Nadia Vale".into(),
            preferred_name: "Nadia".into(),
            aliases: vec!["The Keeper".into()],
            description: "Archivist".into(),
            background: "Raised near the harbour".into(),
            goals: "Find the ledger".into(),
            motivations: "Protect her family".into(),
            secrets: String::new(),
            internal_conflict: String::new(),
            external_conflict: String::new(),
            status: "active".into(),
            role: "supporting".into(),
            public_mask: String::new(),
            vulnerability: String::new(),
            moral_boundary: String::new(),
            notes: String::new(),
            primary_plotline_id: None,
        };
        let id = app.create_character_record(&character).unwrap();
        assert_eq!(id, character.id);
        assert_eq!(app.get_character(id).unwrap(), character);
        assert!(app.can_undo_plugin_character_creation());

        assert_eq!(app.undo_plugin_character_creation().unwrap(), Some(id));
        assert!(app.get_character(id).is_err());
        assert!(app.can_redo_plugin_character_creation());

        assert_eq!(app.redo_plugin_character_creation().unwrap(), Some(id));
        assert_eq!(app.get_character(id).unwrap(), character);
        app.set_custom_field_for_owner(
            CustomFieldOwner::Character(id),
            faction.id,
            &FieldValue::Enum("Harbour Office".into()),
        )
        .unwrap();
        assert!(app.undo_plugin_character_creation().is_err());
        assert_eq!(
            app.custom_field_values_for_owner(CustomFieldOwner::Character(id))
                .unwrap()[0]
                .1,
            Some(FieldValue::Enum("Harbour Office".into()))
        );

        let mut edited = character.clone();
        edited.goals = "Protect the ledger".into();
        app.update_character(&edited).unwrap();
        assert!(app.undo_plugin_character_creation().is_err());
        assert_eq!(app.get_character(id).unwrap(), edited);
    }

    #[test]
    fn planning_board_svg_exports_cards_connectors_and_escaped_text() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(dir.path().join("Board"), "Board").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let first_scene = app.create_scene(chapter, "First", 0).unwrap();
        let second_scene = app.create_scene(chapter, "Second", 1).unwrap();
        let board = app.create_planning_board("<Idea & map>\u{1}").unwrap();
        let first = app
            .add_planning_board_item(board, "scene", &first_scene.to_string(), 0.0, 0.0, "A & B")
            .unwrap();
        let second = app
            .add_planning_board_item(
                board,
                "scene",
                &second_scene.to_string(),
                42.0,
                0.0,
                "Ending",
            )
            .unwrap();
        app.connect_planning_board_items(board, first, second, "<leads>")
            .unwrap();
        let svg = app.planning_board_svg(board).unwrap();
        assert!(svg.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\""));
        assert!(svg.contains("&lt;Idea &amp; map&gt;\u{fffd}"));
        assert!(!svg.contains('\u{1}'));
        assert!(svg.contains("A &amp; B"));
        assert!(svg.contains("&lt;leads&gt;"));
        assert!(svg.contains("marker-end=\"url(#arrow)\""));
    }

    #[test]
    fn confirmed_mention_appearances_are_cross_scene_and_do_not_create_presence() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(dir.path().join("Mentions"), "Mentions").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let first = app.create_scene(chapter, "First", 0).unwrap();
        let second = app.create_scene(chapter, "Second", 1).unwrap();
        let object = app
            .create_story_object("Silver Key", "A small key.")
            .unwrap();
        for (scene, text) in [
            (first, "Mara found the Silver Key."),
            (second, "The Silver Key was missing."),
        ] {
            let (_, hash) = app.load_scene_text(scene).unwrap();
            app.save_scene_text(scene, Some(&hash), text).unwrap();
            let records = app.list_scene_mentions(scene).unwrap();
            let mention = records
                .iter()
                .find(|mention| mention.quote == "Silver Key")
                .unwrap();
            app.confirm_scene_mention(mention.id, MentionEntityKind::Object, &object.to_string())
                .unwrap();
        }
        let appearances = app
            .confirmed_entity_mention_appearances(MentionEntityKind::Object, &object.to_string())
            .unwrap();
        assert_eq!(
            appearances
                .iter()
                .map(|item| item.scene_id)
                .collect::<Vec<_>>(),
            [first, second]
        );
        let first_analysis = app
            .analytics_dataset()
            .unwrap()
            .into_iter()
            .find(|row| row.scene_id == first.to_string())
            .unwrap();
        assert!(first_analysis.characters.is_empty());
    }

    #[test]
    fn assembly_compile_uses_alternate_order_and_exclusion_without_mutating_canonical_order() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(dir.path().join("Novel"), "Novel").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let part = app.create_section("Part", 1).unwrap();
        let first = app.create_scene(chapter, "First", 0).unwrap();
        let second = app.create_scene(chapter, "Second", 1).unwrap();
        let section_scene = app.create_scene(part, "Section Scene", 0).unwrap();
        for (scene, content) in [
            (first, "First canonical prose."),
            (second, "Second canonical prose."),
            (section_scene, "Section scene prose."),
        ] {
            let (_, hash) = app.load_scene_text(scene).unwrap();
            app.save_scene_text(scene, Some(&hash), content).unwrap();
        }
        let assembly = app.create_assembly("Audio Edition").unwrap();
        let front_matter = app
            .create_content_unit(ContentUnitKind::FrontMatter, "Dedication", None, 0, None)
            .unwrap();
        let (_, front_hash) = app.load_content_unit_text(front_matter).unwrap();
        app.save_content_unit_text(front_matter, Some(&front_hash), "For the readers.")
            .unwrap();
        app.add_assembly_content_unit(assembly, front_matter, 0)
            .unwrap();
        let first_item = app.add_assembly_scene(assembly, first, 1).unwrap();
        let second_item = app.add_assembly_scene(assembly, second, 2).unwrap();
        let section_item = app.add_assembly_scene(assembly, section_scene, 3).unwrap();
        app.move_assembly_item(assembly, second_item, 1).unwrap();
        app.set_assembly_item_included(first_item, false).unwrap();
        let ir = app.compile_assembly_ir(assembly).unwrap();
        let chapter_id = chapter.to_string();
        assert_eq!(ir.groups.len(), 2);
        assert!(ir.groups.iter().any(|group| group.id == chapter_id));
        let part_id = part.to_string();
        assert!(ir.groups.iter().any(|group| group.id == part_id));
        assert!(ir.units.iter().any(|unit| {
            unit.id == second_item.to_string()
                && unit.parent_id.as_deref() == Some(chapter_id.as_str())
        }));
        assert!(ir.units.iter().any(|unit| {
            unit.id == section_item.to_string()
                && unit.parent_id.as_deref() == Some(part_id.as_str())
        }));
        assert!(!ir.units.iter().any(|unit| {
            unit.segments
                .iter()
                .any(|segment| segment.document.source.contains("First canonical prose."))
        }));
        let compiled = app.compile_assembly_markdown(assembly).unwrap();
        assert!(compiled.contains("Audio Edition"));
        assert!(compiled.contains("For the readers."));
        assert!(compiled.contains("Second canonical prose."));
        assert!(compiled.contains("Section scene prose."));
        assert!(!compiled.contains("First canonical prose."));
        assert!(
            compiled.find("For the readers.").unwrap()
                < compiled.find("Second canonical prose.").unwrap()
        );
        assert_eq!(
            app.list_scenes(false)
                .unwrap()
                .into_iter()
                .map(|scene| scene.scene.id)
                .collect::<Vec<_>>(),
            [first, second, section_scene]
        );

        let recipe = story_document::EditionRecipe {
            version: 1,
            name: "Audio Edition".into(),
            format: story_document::CompileFormat::Markdown,
            assembly_id: Some(assembly.to_string()),
            output: "exports/compile/audio/manuscript.md".into(),
            metadata_title: None,
            metadata_author: None,
            cover_image: None,
            design: story_document::BookDesign::Manuscript,
            expand_transclusions: false,
            spellcheck: false,
            language: None,
            dictionary: None,
            spelling_engine: story_document::SpellcheckEngine::default(),
            diagnostics: story_document::DiagnosticPolicy::default(),
            presentation: story_document::CompilePresentation::default(),
        };
        app.create_compile_configuration("audio", &recipe).unwrap();
        app.compile_configuration("audio", false).unwrap();
        let artifact =
            fs::read_to_string(dir.path().join("Novel/exports/compile/audio/manuscript.md"))
                .unwrap();
        assert!(artifact.contains("Second canonical prose."));
        assert!(!artifact.contains("First canonical prose."));
    }

    #[test]
    fn scrivener_layout_rules_translate_using_import_roles_and_report_gaps() {
        use std::collections::BTreeMap;
        use story_import::{
            ScrivenerBinderItem, ScrivenerCompileFormatSettings, ScrivenerCompileLayout,
            ScrivenerCompileSettings, ScrivenerDestinationKind as Destination, ScrivenerImportPlan,
            ScrivenerMappingDecision, ScrivenerProjectInventory,
        };
        let item = |id: &str, type_id: &str| ScrivenerBinderItem {
            source_document_id: id.into(),
            parent_source_id: None,
            position: 0,
            title: format!("Internal {id}"),
            type_code: Some("Text".into()),
            area: "draft".into(),
            include_in_compile: Some(true),
            section_type_id: Some(type_id.into()),
            synopsis: None,
            notes_markdown: None,
            content_markdown: Some("canonical".into()),
            embedded_assets: Vec::new(),
            fields: BTreeMap::new(),
            unsupported: Vec::new(),
        };
        let format = ScrivenerCompileFormatSettings {
            source_format_id: "ebook".into(),
            section_layouts: BTreeMap::from([
                ("chapter-type".into(), "hide-chapter".into()),
                ("scene-type".into(), "hide-scene".into()),
            ]),
            text_between_separator_kind: Some("Custom".into()),
            text_between_separator: Some("- - -".into()),
            layouts: BTreeMap::from([
                (
                    "hide-chapter".into(),
                    ScrivenerCompileLayout {
                        source_layout_id: "hide-chapter".into(),
                        include_titles: Some(false),
                        include_text: Some(true),
                        ..ScrivenerCompileLayout::default()
                    },
                ),
                (
                    "hide-scene".into(),
                    ScrivenerCompileLayout {
                        source_layout_id: "hide-scene".into(),
                        include_titles: Some(false),
                        include_text: Some(true),
                        between_separator_kind: Some("Custom".into()),
                        between_separator_text: Some("* * *".into()),
                        ..ScrivenerCompileLayout::default()
                    },
                ),
            ]),
            ..ScrivenerCompileFormatSettings::default()
        };
        let mut private_research = item("private-research", "unmapped-type");
        private_research.area = "research".into();
        let mut excluded_chapter = item("excluded-chapter", "unmapped-type");
        excluded_chapter.include_in_compile = Some(false);
        let mut inventory = ScrivenerProjectInventory {
            source_path: "source.scriv".into(),
            source_fingerprint: "fingerprint".into(),
            title: "Book".into(),
            format_version: Some("2.0".into()),
            creator: None,
            project_metadata: BTreeMap::new(),
            compile_settings: Some(ScrivenerCompileSettings {
                formats: vec![format],
                ..ScrivenerCompileSettings::default()
            }),
            section_types: BTreeMap::from([
                ("chapter-type".into(), "Chapter Heading".into()),
                ("scene-type".into(), "Scene Break".into()),
                ("unmapped-type".into(), "Appendix Note".into()),
            ]),
            level_types: BTreeMap::from([("files".into(), "scene-type".into())]),
            status_labels: BTreeMap::new(),
            items: vec![
                item("chapter", "chapter-type"),
                item("scene", "scene-type"),
                private_research,
                excluded_chapter,
            ],
            warnings: Vec::new(),
            unsupported: Vec::new(),
        };
        let plan = ScrivenerImportPlan {
            decisions: vec![
                ScrivenerMappingDecision {
                    source_document_id: "chapter".into(),
                    destination_kind: Destination::Chapter,
                    title_override: None,
                    include_in_import: true,
                },
                ScrivenerMappingDecision {
                    source_document_id: "scene".into(),
                    destination_kind: Destination::Scene,
                    title_override: None,
                    include_in_import: true,
                },
                ScrivenerMappingDecision {
                    source_document_id: "private-research".into(),
                    destination_kind: Destination::Research,
                    title_override: None,
                    include_in_import: true,
                },
                ScrivenerMappingDecision {
                    source_document_id: "excluded-chapter".into(),
                    destination_kind: Destination::Chapter,
                    title_override: None,
                    include_in_import: true,
                },
            ],
        };
        inventory.items[1].section_type_id = None;
        assert_eq!(
            inventory.effective_section_type_id(&inventory.items[1]),
            Some("scene-type")
        );
        let mapped = scrivener_compile_presentation(&inventory, &plan, "ebook").unwrap();
        assert!(!mapped.presentation.include_chapter_titles);
        assert!(!mapped.presentation.include_scene_titles);
        assert_eq!(
            mapped.presentation.scene_separator.as_deref(),
            Some("* * *")
        );
        assert!(mapped.warnings.is_empty());
        assert_eq!(inventory.items[0].title, "Internal chapter");

        let mut ambiguous = inventory.clone();
        ambiguous.items[1].section_type_id = Some("unmapped-type".into());
        let mapped = scrivener_compile_presentation(&ambiguous, &plan, "ebook").unwrap();
        assert!(
            mapped
                .warnings
                .iter()
                .any(|warning| warning.contains("Internal scene")
                    && warning.contains("Appendix Note")
                    && warning.contains("no layout assignment"))
        );

        let mut numbered = inventory.clone();
        let chapter_layout = numbered.compile_settings.as_mut().unwrap().formats[0]
            .layouts
            .get_mut("hide-chapter")
            .unwrap();
        chapter_layout.include_titles = Some(true);
        chapter_layout.title_prefix = Some("Chapter <$t>\n".into());
        let mapped = scrivener_compile_presentation(&numbered, &plan, "ebook").unwrap();
        assert_eq!(
            mapped.presentation.chapter_title_template.as_deref(),
            Some("Chapter {number}")
        );
        assert!(!mapped.warnings.iter().any(|warning| {
            warning.contains("title prefix/suffix") || warning.contains("chapter title prefixes")
        }));
        assert_eq!(numbered.items[0].title, "Internal chapter");

        let mut named_layout = inventory.clone();
        let format = &mut named_layout.compile_settings.as_mut().unwrap().formats[0];
        format
            .section_layouts
            .insert("chapter-type".into(), "Numbered chapter".into());
        let mut layout = format.layouts.remove("hide-chapter").unwrap();
        layout.source_layout_id = "opaque-source-id".into();
        layout.name = Some("Numbered chapter".into());
        layout.include_titles = Some(true);
        layout.title_prefix = Some("Chapter <$t>\n".into());
        format.layouts.insert("opaque-source-id".into(), layout);
        let mapped = scrivener_compile_presentation(&named_layout, &plan, "ebook").unwrap();
        assert_eq!(
            mapped.presentation.chapter_title_template.as_deref(),
            Some("Chapter {number}")
        );
    }

    #[test]
    fn external_character_association_has_conflict_checked_undo_and_redo() {
        let directory = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let scene = app.create_scene(chapter, "Scene", 0).unwrap();
        let existing = app.create_character("Existing").unwrap();
        let added = app.create_character("Added").unwrap();
        app.link_character(scene, existing, ParticipationRole::Major)
            .unwrap();

        assert!(app.associate_character_from_plugin(scene, added).unwrap());
        assert_eq!(app.scene_character_participation(scene).unwrap().len(), 2);
        assert!(app.can_undo_plugin_character_association());
        assert_eq!(
            app.undo_plugin_character_association().unwrap(),
            Some(added)
        );
        assert_eq!(
            app.scene_character_participation(scene).unwrap(),
            vec![(existing, ParticipationRole::Major)]
        );
        assert!(app.can_redo_plugin_character_association());
        assert_eq!(
            app.redo_plugin_character_association().unwrap(),
            Some(added)
        );
        assert_eq!(app.scene_character_participation(scene).unwrap().len(), 2);

        let other = app.create_character("Other").unwrap();
        app.link_character(scene, other, ParticipationRole::Minor)
            .unwrap();
        assert!(app.undo_plugin_character_association().is_err());
        assert_eq!(app.scene_character_participation(scene).unwrap().len(), 3);
    }

    #[test]
    fn external_character_association_batch_is_atomic_and_conflict_checked() {
        let directory = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let scene = app.create_scene(chapter, "Scene", 0).unwrap();
        let existing = app.create_character("Existing").unwrap();
        let mara = app.create_character("Mara Venn").unwrap();
        let nadia = app.create_character("Nadia Vale").unwrap();
        app.link_character(scene, existing, ParticipationRole::Major)
            .unwrap();

        assert_eq!(
            app.associate_characters_from_plugin(scene, &[mara, nadia])
                .unwrap(),
            Some(mara)
        );
        assert_eq!(app.scene_character_participation(scene).unwrap().len(), 3);
        assert_eq!(
            app.scene_character_participation(scene)
                .unwrap()
                .iter()
                .filter(|(id, role)| {
                    (*id == mara || *id == nadia) && *role == ParticipationRole::Mentioned
                })
                .count(),
            2
        );
        assert_eq!(app.undo_plugin_character_association().unwrap(), Some(mara));
        assert_eq!(
            app.scene_character_participation(scene).unwrap(),
            vec![(existing, ParticipationRole::Major)]
        );
        assert_eq!(app.redo_plugin_character_association().unwrap(), Some(mara));
        assert_eq!(app.scene_character_participation(scene).unwrap().len(), 3);

        let before = app.scene_character_participation(scene).unwrap();
        let ivo = app.create_character("Ivo").unwrap();
        assert!(
            app.associate_characters_from_plugin(scene, &[mara, ivo])
                .is_err()
        );
        assert_eq!(app.scene_character_participation(scene).unwrap(), before);

        let other = app.create_character("Other").unwrap();
        app.link_character(scene, other, ParticipationRole::Minor)
            .unwrap();
        assert!(app.undo_plugin_character_association().is_err());
        assert_eq!(app.scene_character_participation(scene).unwrap().len(), 4);
    }

    #[test]
    fn external_character_relationship_updates_one_direction_with_conflict_checked_undo_redo() {
        let directory = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
        let mara = app.create_character("Mara Venn").unwrap();
        let orin = app.create_character("Orin Hale").unwrap();
        let reverse = CharacterRelationship {
            source_character_id: orin,
            target_character_id: mara,
            public_relationship: "colleagues".into(),
            private_attitude: "Orin trusts Mara".into(),
            hidden_agenda: String::new(),
            leverage: String::new(),
            trust: Some(60),
            notes: String::new(),
        };
        app.set_character_relationship(&reverse).unwrap();
        let forward = CharacterRelationship {
            source_character_id: mara,
            target_character_id: orin,
            public_relationship: "former colleagues".into(),
            private_attitude: "Mara distrusts Orin".into(),
            hidden_agenda: "Protect the atlas".into(),
            leverage: "Knows his old route".into(),
            trust: Some(-35),
            notes: "Synthetic external plugin proposal".into(),
        };
        app.set_character_relationship_from_plugin(&forward)
            .unwrap();
        assert!(
            app.character_relationships(mara)
                .unwrap()
                .contains(&forward)
        );
        assert!(
            app.character_relationships(orin)
                .unwrap()
                .contains(&reverse)
        );
        assert!(app.can_undo_plugin_character_relationship());
        assert!(app.undo_plugin_character_relationship().unwrap());
        assert!(
            !app.character_relationships(mara)
                .unwrap()
                .contains(&forward)
        );
        assert!(
            app.character_relationships(orin)
                .unwrap()
                .contains(&reverse)
        );
        assert!(app.can_redo_plugin_character_relationship());
        assert!(app.redo_plugin_character_relationship().unwrap());
        assert!(
            app.character_relationships(mara)
                .unwrap()
                .contains(&forward)
        );

        let mut author_edit = forward.clone();
        author_edit.private_attitude = "Mara is cautiously curious".into();
        app.set_character_relationship(&author_edit).unwrap();
        assert!(app.undo_plugin_character_relationship().is_err());
        let current_forward =
            app.character_relationships(mara)
                .unwrap()
                .into_iter()
                .find(|relationship| {
                    relationship.source_character_id == mara
                        && relationship.target_character_id == orin
                });
        assert_eq!(
            current_forward,
            Some(author_edit),
            "conflict refusal must preserve the author's later directional edit"
        );
    }

    #[test]
    fn external_relationship_batch_has_one_atomic_conflict_checked_undo_redo() {
        let directory = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
        let mara = app.create_character("Mara Venn").unwrap();
        let orin = app.create_character("Orin Hale").unwrap();
        let nadia = app.create_character("Nadia Vale").unwrap();
        let forward = CharacterRelationship {
            source_character_id: mara,
            target_character_id: orin,
            public_relationship: "former colleagues".into(),
            private_attitude: "Mara distrusts Orin".into(),
            hidden_agenda: String::new(),
            leverage: String::new(),
            trust: Some(-35),
            notes: String::new(),
        };
        let reciprocal = CharacterRelationship {
            source_character_id: orin,
            target_character_id: mara,
            public_relationship: "colleagues".into(),
            private_attitude: "Orin trusts Mara".into(),
            hidden_agenda: String::new(),
            leverage: String::new(),
            trust: Some(60),
            notes: String::new(),
        };
        let second_pair = CharacterRelationship {
            source_character_id: nadia,
            target_character_id: mara,
            public_relationship: "protective".into(),
            private_attitude: String::new(),
            hidden_agenda: String::new(),
            leverage: String::new(),
            trust: Some(10),
            notes: String::new(),
        };

        app.set_character_relationships_from_plugin(&[
            forward.clone(),
            reciprocal.clone(),
            second_pair.clone(),
        ])
        .unwrap();
        assert!(app.can_undo_plugin_character_relationship());
        assert!(
            app.character_relationships(mara)
                .unwrap()
                .contains(&forward)
        );
        assert!(
            app.character_relationships(orin)
                .unwrap()
                .contains(&reciprocal)
        );
        assert!(
            app.character_relationships(nadia)
                .unwrap()
                .contains(&second_pair)
        );
        assert!(app.undo_plugin_character_relationship().unwrap());
        assert!(app.character_relationships(mara).unwrap().is_empty());
        assert!(app.character_relationships(orin).unwrap().is_empty());
        assert!(app.character_relationships(nadia).unwrap().is_empty());
        assert!(app.redo_plugin_character_relationship().unwrap());
        assert!(
            app.character_relationships(mara)
                .unwrap()
                .contains(&forward)
        );
        assert!(
            app.character_relationships(orin)
                .unwrap()
                .contains(&reciprocal)
        );
        assert!(
            app.character_relationships(nadia)
                .unwrap()
                .contains(&second_pair)
        );

        let mut author_edit = second_pair.clone();
        author_edit.private_attitude = "A later author change".into();
        app.set_character_relationship(&author_edit).unwrap();
        assert!(app.undo_plugin_character_relationship().is_err());
        assert!(
            app.character_relationships(mara)
                .unwrap()
                .contains(&forward)
        );
        assert!(
            app.character_relationships(orin)
                .unwrap()
                .contains(&reciprocal)
        );
        assert!(
            app.character_relationships(nadia)
                .unwrap()
                .contains(&author_edit)
        );
    }

    #[test]
    fn external_character_dossier_update_has_field_scoped_undo_and_redo() {
        let directory = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
        let id = app.create_character("Mara Venn").unwrap();
        let fields = BTreeMap::from([
            ("goals".into(), serde_json::json!("Find the hidden ledger")),
            ("primary_plotline_id".into(), serde_json::Value::Null),
        ]);

        let preview = app.preview_plugin_character_update(id, &fields).unwrap();
        assert_eq!(preview.goals, "Find the hidden ledger");
        assert!(app.get_character(id).unwrap().goals.is_empty());
        app.update_character_from_plugin(id, &fields).unwrap();
        assert_eq!(
            app.get_character(id).unwrap().goals,
            "Find the hidden ledger"
        );

        app.set_character_field(id, "background", "A later author edit")
            .unwrap();
        assert!(app.undo_plugin_character_update().unwrap());
        let undone = app.get_character(id).unwrap();
        assert!(undone.goals.is_empty());
        assert_eq!(undone.background, "A later author edit");

        assert!(app.redo_plugin_character_update().unwrap());
        let redone = app.get_character(id).unwrap();
        assert_eq!(redone.goals, "Find the hidden ledger");
        assert_eq!(redone.background, "A later author edit");

        app.set_character_field(id, "goals", "Changed by author")
            .unwrap();
        assert!(app.undo_plugin_character_update().is_err());
        assert_eq!(app.get_character(id).unwrap().goals, "Changed by author");
    }

    #[test]
    fn external_plugin_custom_metadata_update_is_typed_and_conflict_checked() {
        let directory = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
        let character = app.create_character("Mara Venn").unwrap();
        let definition = CustomFieldDefinition {
            id: FieldId::new(),
            name: "Faction".into(),
            field_type: FieldType::Text,
            required: false,
            default_value: None,
            enum_values: Vec::new(),
            reference_kind: None,
        };
        app.define_custom_field_for_owners(&definition, &[CustomFieldOwnerKind::Character])
            .unwrap();
        let owner = CustomFieldOwner::Character(character);
        app.set_custom_field_for_owner(
            owner,
            definition.id,
            &FieldValue::Text("Harbour Office".into()),
        )
        .unwrap();

        let (resolved, before, after) = app
            .preview_plugin_custom_metadata(
                owner,
                definition.id,
                Some(FieldValue::Text("Tower Guard".into())),
            )
            .unwrap();
        assert_eq!(resolved, definition);
        assert_eq!(before, Some(FieldValue::Text("Harbour Office".into())));
        assert_eq!(after, Some(FieldValue::Text("Tower Guard".into())));
        app.set_custom_metadata_from_plugin(owner, definition.id, after)
            .unwrap();
        assert_eq!(
            app.custom_field_values_for_owner(owner).unwrap()[0].1,
            Some(FieldValue::Text("Tower Guard".into()))
        );
        assert!(app.undo_plugin_custom_metadata().unwrap());
        assert_eq!(
            app.custom_field_values_for_owner(owner).unwrap()[0].1,
            Some(FieldValue::Text("Harbour Office".into()))
        );
        assert!(app.redo_plugin_custom_metadata().unwrap());
        assert_eq!(
            app.custom_field_values_for_owner(owner).unwrap()[0].1,
            Some(FieldValue::Text("Tower Guard".into()))
        );
        app.set_custom_field_for_owner(
            owner,
            definition.id,
            &FieldValue::Text("Later author edit".into()),
        )
        .unwrap();
        assert!(app.undo_plugin_custom_metadata().is_err());
        assert_eq!(
            app.custom_field_values_for_owner(owner).unwrap()[0].1,
            Some(FieldValue::Text("Later author edit".into()))
        );
        assert!(
            app.preview_plugin_custom_metadata(owner, definition.id, Some(FieldValue::Integer(4)),)
                .is_err()
        );
    }
}
