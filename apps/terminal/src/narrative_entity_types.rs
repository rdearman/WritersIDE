//! Terminal-facing parsing and labels for existing narrative entity types.
//!
//! The functions translate command/dialogue values into domain enums and
//! stable entity references; persistence and entity behaviour remain in
//! `story_core` and `story_app`.

use super::*;

pub(super) fn parse_story_bible_kind(
    value: &str,
) -> Result<story_core::StoryBibleEntityKind, Box<dyn std::error::Error>> {
    match value {
        "character" => Ok(story_core::StoryBibleEntityKind::Character),
        "location" => Ok(story_core::StoryBibleEntityKind::Location),
        "object" => Ok(story_core::StoryBibleEntityKind::Object),
        "plotline" => Ok(story_core::StoryBibleEntityKind::Plotline),
        "event" => Ok(story_core::StoryBibleEntityKind::Event),
        _ => Err("entity kind must be character, location, object, plotline, or event".into()),
    }
}

pub(super) fn parse_entity(
    kind: &str,
    id: &str,
) -> Result<story_core::EntityRef, Box<dyn std::error::Error>> {
    Ok(match kind {
        "scene" => story_core::EntityRef::Scene(SceneId(id.parse()?)),
        "structural" => story_core::EntityRef::Structural(NodeId(id.parse()?)),
        "character" => story_core::EntityRef::Character(story_core::CharacterId(id.parse()?)),
        "plotline" => story_core::EntityRef::Plotline(story_core::PlotlineId(id.parse()?)),
        "research" => story_core::EntityRef::Research(story_core::ResearchId(id.parse()?)),
        "reading" => story_core::EntityRef::Reading(story_core::ReadingId(id.parse()?)),
        _ => return Err(format!("unknown entity kind: {kind}").into()),
    })
}

pub(super) fn parse_terminal_status(
    value: &str,
) -> Result<SceneStatus, Box<dyn std::error::Error>> {
    Ok(match value {
        "idea" => SceneStatus::Idea,
        "outlined" => SceneStatus::Outlined,
        "ready_to_draft" => SceneStatus::ReadyToDraft,
        "drafting" => SceneStatus::Drafting,
        "draft_complete" => SceneStatus::DraftComplete,
        "revising" => SceneStatus::Revising,
        "complete" => SceneStatus::Complete,
        "imported" => SceneStatus::Imported,
        "archived" => SceneStatus::Archived,
        _ => value
            .strip_prefix("custom_")
            .filter(|suffix| suffix.len() == 5 && suffix.bytes().all(|byte| byte.is_ascii_digit()))
            .and_then(|suffix| suffix.parse::<u16>().ok())
            .filter(|code| *code > 0)
            .map(SceneStatus::Custom)
            .ok_or_else(|| format!("unknown scene status: {value}"))?,
    })
}

pub(super) fn parse_participation_role(
    value: &str,
) -> Result<story_core::ParticipationRole, Box<dyn std::error::Error>> {
    Ok(match value {
        "pov" => story_core::ParticipationRole::Pov,
        "major" => story_core::ParticipationRole::Major,
        "minor" => story_core::ParticipationRole::Minor,
        "off_camera" => story_core::ParticipationRole::OffCamera,
        "mentioned" => story_core::ParticipationRole::Mentioned,
        _ => return Err(format!("unknown participation role: {value}").into()),
    })
}

pub(super) fn participation_role_label(
    role: Option<story_core::ParticipationRole>,
) -> &'static str {
    match role {
        None => "Unassigned",
        Some(story_core::ParticipationRole::Pov) => "POV",
        Some(story_core::ParticipationRole::Major) => "Major",
        Some(story_core::ParticipationRole::Minor) => "Minor",
        Some(story_core::ParticipationRole::OffCamera) => "Off-camera",
        Some(story_core::ParticipationRole::Mentioned) => "Mentioned",
    }
}
