//! Scrivener compile-layout interpretation and WIDE publication projection.

use super::{AppError, Result};
use serde::{Deserialize, Serialize};
use story_core::{ContentUnitId, SceneId};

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

pub(super) type ScrivenerPublicationEntities =
    std::collections::BTreeMap<String, Vec<(Option<SceneId>, Option<ContentUnitId>)>>;

pub(super) fn scrivener_format_display_name(source_id: &str, index: usize) -> String {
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

pub(super) fn scrivener_profile_recipe(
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

pub(super) fn scrivener_profile_warning_diagnostics(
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
