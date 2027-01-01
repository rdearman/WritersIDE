//! Rendering for reviewable plugin proposals and local AI requests.
//!
//! This module owns preview text and status presentation; validation and
//! application of accepted changes remain in the plugin proposal workflow.

use crate::{
    AppState, HelpPanel, PluginAiRequestPreview, PluginCharacterAssociationPreview,
    PluginCharacterProposalPreview, PluginCharacterUpdatePreview, PluginCustomMetadataPreview,
    PluginExecution, PluginOutlineMovePreview, PluginOutlineProposalPreview, PluginProposalPreview,
    PluginRelationshipProposalPreview, WriterApp, custom_field_display_value,
};
use story_plugin_host::PluginProposal;

pub(super) fn plugin_ai_result_panel(preview: &PluginAiRequestPreview, text: &str) -> HelpPanel {
    let safe_text = text
        .chars()
        .map(|character| {
            if character.is_control() && character != '\n' && character != '\t' {
                '�'
            } else {
                character
            }
        })
        .collect::<String>();
    let mut lines = vec![
        format!(
            "{} · {} · local Ollama",
            preview.plugin_name, preview.command_label
        ),
        format!(
            "Model: {} · generated text is an untrusted suggestion",
            preview.model
        ),
        String::new(),
    ];
    lines.extend(safe_text.lines().map(str::to_owned));
    HelpPanel {
        title: "Plugin AI Result".into(),
        lines,
        scroll: 0,
    }
}

pub(super) fn plugin_execution_status(execution: &PluginExecution) -> String {
    let response = &execution.response;
    let detail = response
        .message
        .as_deref()
        .map(safe_plugin_message)
        .filter(|message| !message.is_empty());
    if !response.proposals.is_empty() {
        if response
            .proposals
            .iter()
            .all(|proposal| matches!(proposal, PluginProposal::AiGenerate { .. }))
        {
            "Plugin requested WIDE-brokered local AI generation · review the request and press Enter to send, or Esc to cancel".into()
        } else {
            format!(
                "Plugin returned {} proposed change(s) for WIDE review{}",
                response.proposals.len(),
                detail.map_or(String::new(), |message| format!(" · {message}"))
            )
        }
    } else if response.status == story_plugin_host::PluginResponseStatus::Cancelled {
        detail.unwrap_or_else(|| "Plugin command cancelled".into())
    } else if response.status == story_plugin_host::PluginResponseStatus::Error {
        format!(
            "Plugin command reported an error{}",
            detail.map_or(String::new(), |message| format!(" · {message}"))
        )
    } else {
        detail.unwrap_or_else(|| {
            format!(
                "Plugin command completed in {} ms",
                execution.elapsed.as_millis()
            )
        })
    }
}

pub(super) fn plugin_proposal_panel(preview: &PluginProposalPreview) -> HelpPanel {
    let proposal = preview.replace_range.map_or_else(
        || format!("Insertion point: byte {}", preview.byte_offset),
        |(start, end)| format!("Replace selected bytes: {start}..{end}"),
    );
    let mut lines = vec![
        format!("{} · {}", preview.plugin_name, preview.command_label),
        format!("Target buffer: {}", preview.buffer_id),
        proposal,
        String::new(),
    ];
    lines.extend(preview.text.lines().take(12).map(str::to_owned));
    if preview.text.lines().count() > 12 {
        lines.push("… preview truncated; applying inserts the complete proposed text".into());
    }
    lines.push(String::new());
    lines.push("Enter applies as one undoable insertion · Esc rejects".into());
    HelpPanel {
        title: "Plugin Proposed Change".into(),
        lines,
        scroll: 0,
    }
}

pub(super) fn plugin_character_proposal_panel(
    preview: &PluginCharacterProposalPreview,
) -> HelpPanel {
    let mut lines = vec![
        format!("{} · {}", preview.plugin_name, preview.command_label),
        String::new(),
        format!(
            "Create {} Character{}",
            preview.characters.len(),
            if preview.characters.len() == 1 {
                ""
            } else {
                "s"
            }
        ),
    ];
    for character in &preview.characters {
        lines.push(String::new());
        lines.push(format!(
            "{} · {} · {}",
            character.full_name, character.role, character.status
        ));
        if !character.preferred_name.is_empty() && character.preferred_name != character.full_name {
            lines.push(format!("Preferred name: {}", character.preferred_name));
        }
        if !character.aliases.is_empty() {
            lines.push(format!("Aliases: {}", character.aliases.join(", ")));
        }
        for (label, value) in [
            ("Description", &character.description),
            ("Background", &character.background),
            ("Goals", &character.goals),
            ("Motivations", &character.motivations),
            ("Notes", &character.notes),
        ] {
            if !value.trim().is_empty() {
                lines.push(format!("{label}: {value}"));
            }
        }
    }
    lines.extend([
        String::new(),
        "Enter creates these Characters through WIDE · Esc rejects".into(),
    ]);
    HelpPanel {
        title: "Plugin Proposed Character".into(),
        lines,
        scroll: 0,
    }
}

pub(super) fn plugin_character_update_panel(preview: &PluginCharacterUpdatePreview) -> HelpPanel {
    let mut lines = vec![
        format!("{} · {}", preview.plugin_name, preview.command_label),
        String::new(),
        format!("Update Character: {}", preview.after.full_name),
        String::new(),
    ];
    for (field, value) in &preview.fields {
        let label = match field.as_str() {
            "preferred_name" => "Preferred name",
            "aliases" => "Aliases",
            "description" => "Description",
            "background" => "Background",
            "goals" => "Goals",
            "motivations" => "Motivations",
            "secrets" => "Secrets",
            "internal_conflict" => "Internal conflict",
            "external_conflict" => "External conflict",
            "status" => "Status",
            "role" => "Role",
            "public_mask" => "Public mask",
            "vulnerability" => "Vulnerability",
            "moral_boundary" => "Moral boundary",
            "notes" => "Notes",
            "primary_plotline_id" => "Primary plotline",
            _ => field,
        };
        let current = plugin_character_field_display(&preview.before, field);
        let proposed = plugin_character_field_display(&preview.after, field);
        lines.push(format!("{label}: {current} → {proposed}"));
        if value.is_null() && field == "primary_plotline_id" {
            lines.pop();
            lines.push(format!("{label}: {current} → (none)"));
        }
    }
    lines.extend([
        String::new(),
        "Enter applies through WIDE · Undo restores changed fields · Esc rejects".into(),
    ]);
    HelpPanel {
        title: "Plugin Proposed Character Update".into(),
        lines,
        scroll: 0,
    }
}

fn plugin_custom_metadata_owner_label(
    app: &WriterApp,
    owner: story_core::CustomFieldOwner,
) -> String {
    match owner {
        story_core::CustomFieldOwner::Book(_) => app
            .get_project()
            .map(|project| format!("Book: {}", project.title))
            .unwrap_or_else(|_| "Book".into()),
        story_core::CustomFieldOwner::Section(id) | story_core::CustomFieldOwner::Chapter(id) => {
            app.list_structural_nodes()
                .ok()
                .and_then(|nodes| nodes.into_iter().find(|node| node.id == id))
                .map(|node| format!("{}: {}", node.kind, node.title))
                .unwrap_or_else(|| "Structural item".into())
        }
        story_core::CustomFieldOwner::Scene(id) => app
            .get_scene(id)
            .map(|record| format!("Scene: {}", record.scene.title))
            .unwrap_or_else(|_| "Scene".into()),
        story_core::CustomFieldOwner::Character(id) => app
            .get_character(id)
            .map(|character| format!("Character: {}", character.full_name))
            .unwrap_or_else(|_| "Character".into()),
    }
}

pub(super) fn plugin_custom_metadata_panel(
    state: &AppState,
    preview: &PluginCustomMetadataPreview,
) -> HelpPanel {
    let before = custom_field_display_value(state, &preview.definition, preview.before.clone());
    let after = custom_field_display_value(state, &preview.definition, preview.after.clone());
    HelpPanel {
        title: "Plugin Proposed Metadata Update".into(),
        lines: vec![
            format!("{} · {}", preview.plugin_name, preview.command_label),
            plugin_custom_metadata_owner_label(&state.app, preview.owner),
            format!("{}: {before} → {after}", preview.definition.name),
            format!("Type: {:?}", preview.definition.field_type),
            String::new(),
            "Enter applies through WIDE · Undo restores this field · Esc rejects".into(),
        ],
        scroll: 0,
    }
}

fn plugin_character_field_display(character: &story_core::Character, field: &str) -> String {
    match field {
        "preferred_name" => character.preferred_name.clone(),
        "aliases" => character.aliases.join(", "),
        "description" => character.description.clone(),
        "background" => character.background.clone(),
        "goals" => character.goals.clone(),
        "motivations" => character.motivations.clone(),
        "secrets" => character.secrets.clone(),
        "internal_conflict" => character.internal_conflict.clone(),
        "external_conflict" => character.external_conflict.clone(),
        "status" => character.status.clone(),
        "role" => character.role.clone(),
        "public_mask" => character.public_mask.clone(),
        "vulnerability" => character.vulnerability.clone(),
        "moral_boundary" => character.moral_boundary.clone(),
        "notes" => character.notes.clone(),
        "primary_plotline_id" => character
            .primary_plotline_id
            .map(|id| id.to_string())
            .unwrap_or_else(|| "(none)".into()),
        _ => "(unsupported field)".into(),
    }
}

pub(super) fn plugin_character_association_panel(
    preview: &PluginCharacterAssociationPreview,
) -> HelpPanel {
    let mut lines = vec![
        format!("{} · {}", preview.plugin_name, preview.command_label),
        String::new(),
        format!(
            "Associate {} Character(s) with Scene:",
            preview.characters.len()
        ),
        preview.scene_title.clone(),
        String::new(),
    ];
    lines.extend(
        preview
            .characters
            .iter()
            .enumerate()
            .map(|(index, (_, name))| format!("{}. {name}", index + 1)),
    );
    lines.extend([
        String::new(),
        "Enter applies through WIDE's project service as one undoable change · Esc rejects".into(),
    ]);
    HelpPanel {
        title: "Plugin Proposed Character Association".into(),
        lines,
        scroll: 0,
    }
}

pub(super) fn plugin_outline_proposal_panel(preview: &PluginOutlineProposalPreview) -> HelpPanel {
    let mut lines = vec![
        format!("{} · {}", preview.plugin_name, preview.command_label),
        String::new(),
        format!("Create {} outline items:", preview.items.len()),
        format!("Parent: {}", preview.parent_id),
        String::new(),
    ];
    for (index, (kind, title, synopsis)) in preview.items.iter().enumerate() {
        let kind = match kind {
            story_core::NodeKind::Section => "Section",
            story_core::NodeKind::Chapter => "Chapter",
            _ => "Outline item",
        };
        lines.push(format!("{}. [{kind}] {title}", index + 1));
        lines.push(format!(
            "   Synopsis: {}",
            synopsis
                .as_deref()
                .filter(|value| !value.is_empty())
                .unwrap_or("(empty)")
        ));
    }
    lines.extend([
        String::new(),
        "Enter creates one undoable batch through WIDE · Esc rejects".into(),
    ]);
    HelpPanel {
        title: "Plugin Proposed Outline Item".into(),
        lines,
        scroll: 0,
    }
}

pub(super) fn plugin_outline_move_panel(preview: &PluginOutlineMovePreview) -> HelpPanel {
    let duplicating = preview.direction == "duplicate";
    let converting = preview.direction.starts_with("convert-to-");
    let target_kind = preview.direction.strip_prefix("convert-to-").unwrap_or("");
    let target_label = match target_kind {
        "section" => "Section",
        "chapter" => "Chapter",
        _ => "structural item",
    };
    let (title, action, final_line) = if duplicating {
        (
            "Plugin Proposed Outline Duplication",
            format!(
                "Duplicate ‘{}’ and its complete subtree?",
                preview.item_title
            ),
            "Enter duplicates · Esc rejects",
        )
    } else if converting {
        (
            "Plugin Proposed Outline Conversion",
            format!(
                "Convert ‘{}’ and its complete subtree to a {target_label}?",
                preview.item_title
            ),
            "Enter converts · Esc rejects",
        )
    } else {
        (
            "Plugin Proposed Outline Movement",
            format!(
                "Move ‘{}’ {} one Outline position?",
                preview.item_title, preview.direction
            ),
            "Enter moves · Esc rejects",
        )
    };
    HelpPanel {
        title: title.into(),
        lines: vec![
            format!("{} · {}", preview.plugin_name, preview.command_label),
            String::new(),
            action,
            format!("Target: {}", preview.item_id),
            if duplicating {
                "WIDE will use its existing recursive copy service.".into()
            } else if converting {
                "WIDE will validate and convert the complete subtree in one transaction.".into()
            } else {
                "WIDE will use its existing cross-parent hierarchy rules.".into()
            },
            "The accepted operation has guarded structural Undo/Redo.".into(),
            String::new(),
            final_line.into(),
        ],
        scroll: 0,
    }
}

pub(super) fn plugin_relationship_proposal_panel(
    preview: &PluginRelationshipProposalPreview,
) -> HelpPanel {
    let mut lines = vec![
        format!("{} · {}", preview.plugin_name, preview.command_label),
        String::new(),
        format!(
            "{} directed relationship change(s):",
            preview.relationships.len()
        ),
    ];
    for (index, (relationship, source_name, target_name)) in
        preview.relationships.iter().enumerate()
    {
        lines.extend([
            String::new(),
            format!("{}. {} → {}", index + 1, source_name, target_name),
            format!("   Public: {}", relationship.public_relationship),
            format!("   Private attitude: {}", relationship.private_attitude),
            format!("   Hidden agenda: {}", relationship.hidden_agenda),
            format!("   Leverage: {}", relationship.leverage),
            format!(
                "   Trust: {}",
                relationship
                    .trust
                    .map_or("unset".into(), |value| value.to_string())
            ),
            format!("   Notes: {}", relationship.notes),
        ]);
    }
    lines.extend([
        String::new(),
        "Each direction is independent · Enter applies one undoable batch · Esc rejects".into(),
    ]);
    HelpPanel {
        title: if preview.relationships.len() == 1 {
            "Plugin Proposed Character Relationship".into()
        } else {
            "Plugin Proposed Character Relationships".into()
        },
        lines,
        scroll: 0,
    }
}

pub(super) fn plugin_ai_request_panel(preview: &PluginAiRequestPreview) -> HelpPanel {
    let source_lines = preview
        .source_text
        .lines()
        .map(|line| {
            line.chars()
                .map(|character| {
                    if character.is_control() && character != '\t' {
                        '�'
                    } else {
                        character
                    }
                })
                .collect::<String>()
        })
        .collect::<Vec<_>>();
    let mut lines = vec![
        format!("{} · {}", preview.plugin_name, preview.command_label),
        "Provider: local Ollama at 127.0.0.1:11434".into(),
        format!("Model: {}", preview.model),
        format!(
            "Source: {} bytes · not sent until you confirm",
            preview.source_text.len()
        ),
        format!("Instruction: {}", safe_plugin_message(&preview.instruction)),
        String::new(),
        "Source preview:".into(),
    ];
    if source_lines.is_empty() {
        lines.push("(empty source)".into());
    } else {
        lines.extend(source_lines);
    }
    lines.extend([
        String::new(),
        "Enter sends this source to the local provider · Esc cancels".into(),
    ]);
    HelpPanel {
        title: "Plugin AI Request".into(),
        lines,
        scroll: 0,
    }
}

pub(super) fn safe_plugin_message(message: &str) -> String {
    message
        .chars()
        .filter(|character| !character.is_control())
        .take(400)
        .collect()
}
