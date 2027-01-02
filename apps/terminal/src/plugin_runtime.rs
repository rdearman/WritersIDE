//! Permission-aware external plugin execution and WIDE-brokered local AI workers.
//!
//! This module captures project and buffer revisions, constructs the versioned
//! invocation context, runs isolated worker operations and validates results
//! before handing accepted proposals back to WIDE services.

use crate::plugin_invocation::prepare_external_plugin_invocation;
use crate::plugin_proposal_rendering::{
    plugin_ai_request_panel, plugin_character_association_panel, plugin_character_proposal_panel,
    plugin_character_update_panel, plugin_custom_metadata_panel, plugin_outline_move_panel,
    plugin_outline_proposal_panel, plugin_proposal_panel, plugin_relationship_proposal_panel,
};
use crate::plugin_proposals::{
    plugin_character_from_proposal, plugin_outline_parent, resolve_local_ai_model,
    selected_plugin_metadata_owner, validate_plugin_outline_child,
};
use crate::{
    AppState, OutlineRow, PluginAiRequestPreview, PluginCharacterAssociationPreview,
    PluginCharacterProposalPreview, PluginCharacterUpdatePreview, PluginCustomMetadataPreview,
    PluginOutlineMovePreview, PluginOutlineProposalPreview, PluginProposalPreview,
    PluginRelationshipProposalPreview, RawModeGuard, focused_outline_row,
    outline_row_selection_key, parse_plugin_custom_metadata_owner, restore, setup,
};
use ratatui::{Terminal, backend::CrosstermBackend};
use std::{
    io,
    sync::{Arc, atomic::AtomicBool, mpsc},
    thread,
};
use story_plugin_host::{
    CancellationToken, IsolationMode, PluginExecution, PluginHost, PluginInvocation,
    PluginProposal, PluginTerminalMode, RunnerConfig,
};

pub(super) struct PluginAiCompletion {
    pub(super) preview: PluginAiRequestPreview,
    pub(super) result: Result<String, String>,
}

pub(super) struct PendingPluginAiWorker {
    pub(super) receiver: mpsc::Receiver<PluginAiCompletion>,
    pub(super) join: Option<thread::JoinHandle<()>>,
    pub(super) dismissed: Arc<AtomicBool>,
}

#[derive(Clone, Debug)]
pub(super) struct CapturedPluginBuffer {
    pub(super) project_id: String,
    pub(super) project_revision: String,
    pub(super) buffer_id: String,
    pub(super) buffer_revision: u64,
    pub(super) byte_offset: usize,
    pub(super) selection_range: Option<(usize, usize)>,
    pub(super) cursor: (usize, usize),
    pub(super) source: String,
    pub(super) selection_text: Option<String>,
}

pub(super) struct PendingPluginInvocation {
    pub(super) plugin_id: String,
    pub(super) command_id: String,
    pub(super) context_name: String,
    pub(super) command_label: String,
    pub(super) parameters: serde_json::Value,
    pub(super) requires: Vec<String>,
    pub(super) terminal_access: bool,
}

pub(super) struct PreparedExternalPluginInvocation {
    pub(super) request: PendingPluginInvocation,
    pub(super) captured_buffer: Option<CapturedPluginBuffer>,
    pub(super) invocation: PluginInvocation,
    pub(super) isolation: IsolationMode,
}

pub(super) struct PluginWorkerCompletion {
    pub(super) prepared: PreparedExternalPluginInvocation,
    pub(super) result: Result<PluginExecution, String>,
}

pub(super) struct PendingPluginWorker {
    pub(super) receiver: mpsc::Receiver<PluginWorkerCompletion>,
    pub(super) cancellation: CancellationToken,
    pub(super) join: Option<thread::JoinHandle<()>>,
}

impl Drop for PendingPluginWorker {
    fn drop(&mut self) {
        self.cancellation.cancel();
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

pub(super) fn invoke_external_plugin(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    state: &mut AppState,
    raw_mode: &mut RawModeGuard,
    request: PendingPluginInvocation,
) -> Result<PluginExecution, Box<dyn std::error::Error>> {
    let prepared = prepare_external_plugin_invocation(state, request)?;
    restore(terminal)?;
    raw_mode.suspend()?;
    let invocation_result = state
        .plugin_host
        .as_ref()
        .ok_or("Plugin host became unavailable")?
        .invoke(
            &prepared.request.plugin_id,
            &prepared.request.command_id,
            &prepared.request.context_name,
            &prepared.invocation,
            RunnerConfig {
                isolation: prepared.isolation.clone(),
                terminal_mode: if prepared.request.terminal_access {
                    PluginTerminalMode::ControllingTerminal
                } else {
                    PluginTerminalMode::ProtocolOnly
                },
                ..RunnerConfig::default()
            },
            &CancellationToken::default(),
        );
    let resume_result = raw_mode.resume();
    let terminal_result = setup();
    *terminal = terminal_result?;
    resume_result?;
    let execution = invocation_result?;
    finish_external_plugin(state, prepared, execution)
}

pub(super) fn finish_external_plugin(
    state: &mut AppState,
    prepared: PreparedExternalPluginInvocation,
    mut execution: PluginExecution,
) -> Result<PluginExecution, Box<dyn std::error::Error>> {
    let PreparedExternalPluginInvocation {
        request,
        captured_buffer,
        invocation,
        isolation: _,
    } = prepared;
    let current_host = state
        .plugin_host
        .as_ref()
        .ok_or("Plugin host became unavailable")?;
    execution.response = current_host.revalidate_completed_response(
        &request.plugin_id,
        &request.command_id,
        &request.context_name,
        &invocation,
        execution.response.clone(),
    )?;
    if !execution.response.proposals.is_empty() {
        match (captured_buffer, execution.response.proposals.as_slice()) {
            (
                _,
                [
                    PluginProposal::AiGenerate {
                        model,
                        instruction,
                        source_text,
                    },
                ],
            ) => {
                let model = resolve_local_ai_model(
                    state
                        .plugin_host
                        .as_ref()
                        .and_then(PluginHost::local_ai_model),
                    model,
                );
                let preview = PluginAiRequestPreview {
                    plugin_name: request.plugin_id.clone(),
                    command_label: request.command_label,
                    model,
                    instruction: instruction.clone(),
                    source_text: source_text.clone(),
                };
                state.help_panel = Some(plugin_ai_request_panel(&preview));
                state.plugin_proposal_state.set_ai_request(preview);
            }
            (
                _,
                [
                    PluginProposal::SetCustomMetadata {
                        project_id,
                        expected_project_revision,
                        owner_kind,
                        owner_id,
                        field_id,
                        value,
                    },
                ],
            ) if invocation.context.project_id.as_deref() == Some(project_id)
                && invocation.context.project_revision.as_deref()
                    == Some(expected_project_revision)
                && invocation
                    .context
                    .values
                    .get("metadata_owner_kind")
                    .and_then(serde_json::Value::as_str)
                    == Some(owner_kind)
                && invocation
                    .context
                    .values
                    .get("metadata_owner_id")
                    .and_then(serde_json::Value::as_str)
                    == Some(owner_id) =>
            {
                let owner = parse_plugin_custom_metadata_owner(owner_kind, owner_id)?;
                if selected_plugin_metadata_owner(state) != Some(owner) {
                    return Err("plugin metadata target is no longer the selected item".into());
                }
                let field_id = story_core::FieldId(uuid::Uuid::parse_str(field_id)?);
                let value = value
                    .clone()
                    .map(serde_json::from_value::<story_core::FieldValue>)
                    .transpose()?;
                let (definition, before, after) = state
                    .app
                    .preview_plugin_custom_metadata(owner, field_id, value)?;
                let preview = PluginCustomMetadataPreview {
                    plugin_name: request.plugin_id.clone(),
                    command_label: request.command_label,
                    project_id: project_id.clone(),
                    project_revision: expected_project_revision.clone(),
                    owner,
                    definition,
                    before,
                    after,
                };
                state.help_panel = Some(plugin_custom_metadata_panel(state, &preview));
                state.plugin_proposal_state.set_custom_metadata(preview);
            }
            (
                _,
                [
                    PluginProposal::UpdateCharacter {
                        project_id,
                        expected_project_revision,
                        character_id,
                        fields,
                    },
                ],
            ) if invocation.context.project_id.as_deref() == Some(project_id)
                && invocation.context.project_revision.as_deref()
                    == Some(expected_project_revision)
                && invocation
                    .context
                    .values
                    .get("character_id")
                    .and_then(serde_json::Value::as_str)
                    == Some(character_id) =>
            {
                let character_id = story_core::CharacterId(uuid::Uuid::parse_str(character_id)?);
                let before = state.app.get_character(character_id)?;
                let after = state
                    .app
                    .preview_plugin_character_update(character_id, fields)?;
                let preview = PluginCharacterUpdatePreview {
                    plugin_name: request.plugin_id.clone(),
                    command_label: request.command_label,
                    project_id: project_id.clone(),
                    project_revision: expected_project_revision.clone(),
                    before,
                    after,
                    fields: fields.clone(),
                };
                state.help_panel = Some(plugin_character_update_panel(&preview));
                state.plugin_proposal_state.set_character_update(preview);
            }
            (_, proposals)
                if !proposals.is_empty()
                    && proposals.iter().all(|proposal| {
                        matches!(proposal, PluginProposal::CreateCharacter { .. })
                    })
                    && matches!(
                        &proposals[0],
                        PluginProposal::CreateCharacter {
                            project_id,
                            expected_project_revision,
                            ..
                        } if invocation.context.project_id.as_deref() == Some(project_id)
                            && invocation.context.project_revision.as_deref()
                                == Some(expected_project_revision)
                    ) =>
            {
                let (project_id, expected_project_revision) = match &proposals[0] {
                    PluginProposal::CreateCharacter {
                        project_id,
                        expected_project_revision,
                        ..
                    } => (project_id, expected_project_revision),
                    _ => unreachable!("guarded homogeneous Character proposals"),
                };
                let characters = proposals
                    .iter()
                    .map(|proposal| {
                        let PluginProposal::CreateCharacter { name, fields, .. } = proposal else {
                            unreachable!("guarded homogeneous Character proposals")
                        };
                        plugin_character_from_proposal(name, fields)
                    })
                    .collect::<Result<Vec<_>, _>>();
                match characters {
                    Ok(characters) if !characters.is_empty() => {
                        let preview = PluginCharacterProposalPreview {
                            plugin_name: request.plugin_id.clone(),
                            command_label: request.command_label,
                            project_id: project_id.clone(),
                            project_revision: expected_project_revision.clone(),
                            characters,
                        };
                        state.help_panel = Some(plugin_character_proposal_panel(&preview));
                        state.plugin_proposal_state.set_character_creation(preview);
                    }
                    Ok(_) => {
                        state.message =
                            "Plugin Character proposal was empty · project unchanged".into();
                    }
                    Err(error) => {
                        state.message = format!("Plugin Character proposal was rejected: {error}");
                    }
                }
            }
            (
                _,
                [
                    PluginProposal::AssociateCharacter {
                        project_id,
                        expected_project_revision,
                        scene_id,
                        character_id,
                    },
                ],
            ) if invocation.context.project_id.as_deref() == Some(project_id)
                && invocation.context.project_revision.as_deref()
                    == Some(expected_project_revision)
                && invocation.context.scene_id.as_deref() == Some(scene_id) =>
            {
                let scene_id = story_core::SceneId(uuid::Uuid::parse_str(scene_id)?);
                let character_id = story_core::CharacterId(uuid::Uuid::parse_str(character_id)?);
                let scene = state.app.get_scene(scene_id)?;
                let character = state.app.get_character(character_id)?;
                let preview = PluginCharacterAssociationPreview {
                    plugin_name: request.plugin_id.clone(),
                    command_label: request.command_label,
                    project_id: project_id.clone(),
                    project_revision: expected_project_revision.clone(),
                    scene_id,
                    scene_title: scene.scene.title,
                    characters: vec![(character_id, character.full_name)],
                };
                state.help_panel = Some(plugin_character_association_panel(&preview));
                state
                    .plugin_proposal_state
                    .set_character_association(preview);
            }
            (
                _,
                [
                    PluginProposal::AssociateCharacters {
                        project_id,
                        expected_project_revision,
                        scene_id,
                        character_ids,
                    },
                ],
            ) if invocation.context.project_id.as_deref() == Some(project_id)
                && invocation.context.project_revision.as_deref()
                    == Some(expected_project_revision)
                && invocation.context.scene_id.as_deref() == Some(scene_id) =>
            {
                let scene_id = story_core::SceneId(uuid::Uuid::parse_str(scene_id)?);
                let scene = state.app.get_scene(scene_id)?;
                let mut characters = Vec::with_capacity(character_ids.len());
                for id in character_ids {
                    let character_id = story_core::CharacterId(uuid::Uuid::parse_str(id)?);
                    let character = state.app.get_character(character_id)?;
                    characters.push((character_id, character.full_name));
                }
                let preview = PluginCharacterAssociationPreview {
                    plugin_name: request.plugin_id.clone(),
                    command_label: request.command_label,
                    project_id: project_id.clone(),
                    project_revision: expected_project_revision.clone(),
                    scene_id,
                    scene_title: scene.scene.title,
                    characters,
                };
                state.help_panel = Some(plugin_character_association_panel(&preview));
                state
                    .plugin_proposal_state
                    .set_character_association(preview);
            }
            (_, proposals)
                if !proposals.is_empty()
                    && proposals.iter().all(|proposal| {
                        matches!(proposal, PluginProposal::CreateOutlineItem { .. })
                    })
                    && matches!(
                        &proposals[0],
                        PluginProposal::CreateOutlineItem {
                            project_id,
                            expected_project_revision,
                            parent_id,
                            ..
                        } if invocation.context.project_id.as_deref() == Some(project_id)
                            && invocation.context.project_revision.as_deref()
                                == Some(expected_project_revision)
                            && invocation
                                .context
                                .values
                                .get("outline_parent_id")
                                .and_then(|value| value.as_str())
                                == Some(parent_id)
                    ) =>
            {
                let PluginProposal::CreateOutlineItem {
                    project_id,
                    expected_project_revision,
                    parent_id,
                    ..
                } = &proposals[0]
                else {
                    unreachable!("guarded outline proposal batch")
                };
                let (parent, selected_parent_id) = plugin_outline_parent(state)?;
                if selected_parent_id != *parent_id {
                    state.message = "Plugin outline proposal expired because the selected parent changed; project unchanged".into();
                } else {
                    for proposal in proposals {
                        let PluginProposal::CreateOutlineItem { kind, .. } = proposal else {
                            unreachable!("guarded outline proposal batch")
                        };
                        let kind = match kind.as_str() {
                            "section" => story_core::NodeKind::Section,
                            "chapter" => story_core::NodeKind::Chapter,
                            _ => {
                                return Err(
                                    "plugin proposed an unsupported outline item kind".into()
                                );
                            }
                        };
                        validate_plugin_outline_child(state, parent, kind)?;
                    }
                    let preview = PluginOutlineProposalPreview {
                        plugin_name: request.plugin_id.clone(),
                        command_label: request.command_label,
                        project_id: project_id.clone(),
                        project_revision: expected_project_revision.clone(),
                        parent_id: parent_id.clone(),
                        parent,
                        position: state.app.next_outline_item_position(parent)?,
                        items: proposals
                            .iter()
                            .map(|proposal| match proposal {
                                PluginProposal::CreateOutlineItem {
                                    kind,
                                    title,
                                    synopsis,
                                    ..
                                } => {
                                    let kind = match kind.as_str() {
                                        "section" => story_core::NodeKind::Section,
                                        "chapter" => story_core::NodeKind::Chapter,
                                        _ => unreachable!("host validated outline kind"),
                                    };
                                    (kind, title.clone(), synopsis.clone())
                                }
                                _ => unreachable!("guarded outline proposal batch"),
                            })
                            .collect(),
                    };
                    state.help_panel = Some(plugin_outline_proposal_panel(&preview));
                    state.plugin_proposal_state.set_outline_creation(preview);
                }
            }
            (
                _,
                [
                    PluginProposal::MoveOutlineSelection {
                        project_id,
                        expected_project_revision,
                        item_id,
                        direction,
                    },
                ],
            ) if invocation.context.project_id.as_deref() == Some(project_id)
                && invocation.context.project_revision.as_deref()
                    == Some(expected_project_revision)
                && invocation
                    .context
                    .values
                    .get("outline_selected_item_id")
                    .and_then(serde_json::Value::as_str)
                    == Some(item_id) =>
            {
                let current = focused_outline_row(state)
                    .as_ref()
                    .map(outline_row_selection_key);
                if current.as_deref() != Some(item_id) {
                    state.message = "Plugin Outline movement no longer matches the selected item · project unchanged".into();
                } else if let Some(row) = focused_outline_row(state) {
                    let item_title = match &row {
                        OutlineRow::Section { title, .. } | OutlineRow::Chapter { title, .. } => {
                            Some(title.clone())
                        }
                        OutlineRow::Scene(scene_id) => {
                            Some(state.app.get_scene(*scene_id)?.scene.title)
                        }
                        _ => None,
                    };
                    if let Some(item_title) = item_title {
                        let preview = PluginOutlineMovePreview {
                            plugin_name: request.plugin_id.clone(),
                            command_label: request.command_label,
                            project_id: project_id.clone(),
                            project_revision: expected_project_revision.clone(),
                            item_id: item_id.clone(),
                            item_title,
                            direction: direction.clone(),
                        };
                        state.help_panel = Some(plugin_outline_move_panel(&preview));
                        state.plugin_proposal_state.set_outline_movement(preview);
                    } else {
                        state.message = "Plugin Outline movement requires a Section, Chapter, or Scene · project unchanged".into();
                    }
                }
            }
            (
                _,
                [
                    PluginProposal::DuplicateOutlineSelection {
                        project_id,
                        expected_project_revision,
                        item_id,
                    },
                ],
            ) if invocation.context.project_id.as_deref() == Some(project_id)
                && invocation.context.project_revision.as_deref()
                    == Some(expected_project_revision)
                && invocation
                    .context
                    .values
                    .get("outline_selected_item_id")
                    .and_then(serde_json::Value::as_str)
                    == Some(item_id) =>
            {
                let current = focused_outline_row(state)
                    .as_ref()
                    .map(outline_row_selection_key);
                if current.as_deref() != Some(item_id) {
                    state.message = "Plugin Outline duplication no longer matches the selected item · project unchanged".into();
                } else if let Some(
                    row @ (OutlineRow::Section { .. } | OutlineRow::Chapter { .. }),
                ) = focused_outline_row(state)
                {
                    let item_title = match row {
                        OutlineRow::Section { title, .. } | OutlineRow::Chapter { title, .. } => {
                            title
                        }
                        _ => unreachable!("guarded structural outline row"),
                    };
                    let preview = PluginOutlineMovePreview {
                        plugin_name: request.plugin_id.clone(),
                        command_label: request.command_label,
                        project_id: project_id.clone(),
                        project_revision: expected_project_revision.clone(),
                        item_id: item_id.clone(),
                        item_title,
                        direction: "duplicate".into(),
                    };
                    state.help_panel = Some(plugin_outline_move_panel(&preview));
                    state.plugin_proposal_state.set_outline_movement(preview);
                } else {
                    state.message = "Plugin Outline duplication requires a selected Section or Chapter · project unchanged".into();
                }
            }
            (
                _,
                [
                    PluginProposal::ConvertOutlineSelection {
                        project_id,
                        expected_project_revision,
                        item_id,
                        target_kind,
                    },
                ],
            ) if invocation.context.project_id.as_deref() == Some(project_id)
                && invocation.context.project_revision.as_deref()
                    == Some(expected_project_revision)
                && invocation
                    .context
                    .values
                    .get("outline_selected_item_id")
                    .and_then(serde_json::Value::as_str)
                    == Some(item_id) =>
            {
                let current = focused_outline_row(state)
                    .as_ref()
                    .map(outline_row_selection_key);
                let selected = focused_outline_row(state).and_then(|row| match row {
                    OutlineRow::Section { title, .. } => Some(("section", title)),
                    OutlineRow::Chapter { title, .. } => Some(("chapter", title)),
                    _ => None,
                });
                if current.as_deref() != Some(item_id) {
                    state.message = "Plugin Outline conversion no longer matches the selected item · project unchanged".into();
                } else if let Some((source_kind, item_title)) = selected {
                    if !matches!(target_kind.as_str(), "section" | "chapter")
                        || source_kind == target_kind
                    {
                        state.message = "Plugin Outline conversion requires a different Section or Chapter target · project unchanged".into();
                    } else {
                        let preview = PluginOutlineMovePreview {
                            plugin_name: request.plugin_id.clone(),
                            command_label: request.command_label,
                            project_id: project_id.clone(),
                            project_revision: expected_project_revision.clone(),
                            item_id: item_id.clone(),
                            item_title,
                            direction: format!("convert-to-{target_kind}"),
                        };
                        state.help_panel = Some(plugin_outline_move_panel(&preview));
                        state.plugin_proposal_state.set_outline_movement(preview);
                    }
                } else {
                    state.message = "Plugin Outline conversion requires a selected Section or Chapter · project unchanged".into();
                }
            }
            (_, proposals)
                if !proposals.is_empty()
                    && proposals.iter().all(|proposal| {
                        matches!(proposal, PluginProposal::SetCharacterRelationship { .. })
                    })
                    && matches!(
                        &proposals[0],
                        PluginProposal::SetCharacterRelationship {
                            project_id,
                            expected_project_revision,
                            ..
                        } if invocation.context.project_id.as_deref() == Some(project_id)
                            && invocation.context.project_revision.as_deref()
                                == Some(expected_project_revision)
                    ) =>
            {
                let PluginProposal::SetCharacterRelationship {
                    project_id,
                    expected_project_revision,
                    ..
                } = &proposals[0]
                else {
                    unreachable!("guarded homogeneous relationship proposals")
                };
                let mut relationships = Vec::with_capacity(proposals.len());
                for proposal in proposals {
                    let PluginProposal::SetCharacterRelationship {
                        source_character_id,
                        target_character_id,
                        public_relationship,
                        private_attitude,
                        hidden_agenda,
                        leverage,
                        trust,
                        notes,
                        ..
                    } = proposal
                    else {
                        unreachable!("guarded homogeneous relationship proposals")
                    };
                    let source_id =
                        story_core::CharacterId(uuid::Uuid::parse_str(source_character_id)?);
                    let target_id =
                        story_core::CharacterId(uuid::Uuid::parse_str(target_character_id)?);
                    let source = state.app.get_character(source_id)?;
                    let target = state.app.get_character(target_id)?;
                    relationships.push((
                        story_core::CharacterRelationship {
                            source_character_id: source_id,
                            target_character_id: target_id,
                            public_relationship: public_relationship.clone(),
                            private_attitude: private_attitude.clone(),
                            hidden_agenda: hidden_agenda.clone(),
                            leverage: leverage.clone(),
                            trust: *trust,
                            notes: notes.clone(),
                        },
                        source.full_name,
                        target.full_name,
                    ));
                }
                let preview = PluginRelationshipProposalPreview {
                    plugin_name: request.plugin_id.clone(),
                    command_label: request.command_label,
                    project_id: project_id.clone(),
                    project_revision: expected_project_revision.clone(),
                    relationships,
                };
                state.help_panel = Some(plugin_relationship_proposal_panel(&preview));
                state.plugin_proposal_state.set_relationships(preview);
            }
            (
                Some(captured),
                [
                    PluginProposal::InsertText {
                        project_id,
                        expected_project_revision,
                        buffer_id,
                        expected_revision,
                        byte_offset,
                        text,
                    },
                ],
            ) if project_id == &captured.project_id
                && expected_project_revision == &captured.project_revision
                && buffer_id == &captured.buffer_id
                && expected_revision == &captured.buffer_revision.to_string()
                && *byte_offset == captured.byte_offset =>
            {
                state
                    .plugin_proposal_state
                    .set_proposal(PluginProposalPreview {
                        plugin_name: request.plugin_id.clone(),
                        command_label: request.command_label,
                        buffer_id: captured.buffer_id,
                        buffer_revision: captured.buffer_revision,
                        project_id: captured.project_id,
                        project_revision: captured.project_revision,
                        byte_offset: captured.byte_offset,
                        replace_range: None,
                        cursor: captured.cursor,
                        source: captured.source,
                        text: text.clone(),
                    });
                state.help_panel = Some(plugin_proposal_panel(
                    state
                        .plugin_proposal_state
                        .proposal()
                        .expect("preview was just set"),
                ));
            }
            (
                Some(captured),
                [
                    PluginProposal::ReplaceText {
                        project_id,
                        expected_project_revision,
                        buffer_id,
                        expected_revision,
                        start_byte,
                        end_byte,
                        text,
                    },
                ],
            ) if captured.selection_range == Some((*start_byte, *end_byte))
                && project_id == &captured.project_id
                && expected_project_revision == &captured.project_revision
                && buffer_id == &captured.buffer_id
                && expected_revision == &captured.buffer_revision.to_string() =>
            {
                state
                    .plugin_proposal_state
                    .set_proposal(PluginProposalPreview {
                        plugin_name: request.plugin_id.clone(),
                        command_label: request.command_label,
                        buffer_id: captured.buffer_id,
                        buffer_revision: captured.buffer_revision,
                        project_id: captured.project_id,
                        project_revision: captured.project_revision,
                        byte_offset: *start_byte,
                        replace_range: Some((*start_byte, *end_byte)),
                        cursor: captured.cursor,
                        source: captured.source,
                        text: text.clone(),
                    });
                state.help_panel = Some(plugin_proposal_panel(
                    state
                        .plugin_proposal_state
                        .proposal()
                        .expect("preview was just set"),
                ));
            }
            _ => {
                state.message = "Plugin proposal was rejected because it did not match the captured active-buffer insertion target".into();
            }
        }
    }
    Ok(execution)
}

pub(super) fn launch_external_plugin_worker(
    host: PluginHost,
    prepared: PreparedExternalPluginInvocation,
) -> PendingPluginWorker {
    let cancellation = CancellationToken::default();
    let worker_cancellation = cancellation.clone();
    let (sender, receiver) = mpsc::channel();
    let join = thread::spawn(move || {
        let result = host
            .invoke(
                &prepared.request.plugin_id,
                &prepared.request.command_id,
                &prepared.request.context_name,
                &prepared.invocation,
                RunnerConfig {
                    isolation: prepared.isolation.clone(),
                    terminal_mode: PluginTerminalMode::ProtocolOnly,
                    ..RunnerConfig::default()
                },
                &worker_cancellation,
            )
            .map_err(|error| error.to_string());
        let _ = sender.send(PluginWorkerCompletion { prepared, result });
    });
    PendingPluginWorker {
        receiver,
        cancellation,
        join: Some(join),
    }
}

pub(super) fn launch_plugin_ai_worker(
    preview: PluginAiRequestPreview,
) -> Result<PendingPluginAiWorker, String> {
    launch_plugin_ai_worker_with(preview, |preview| {
        story_ollama::OllamaClient::new("http://127.0.0.1:11434", &preview.model)
            .and_then(|client| client.complete_text(&preview.source_text, &preview.instruction))
            .map_err(|error| error.to_string())
    })
}

pub(super) fn launch_plugin_ai_worker_with<F>(
    preview: PluginAiRequestPreview,
    request: F,
) -> Result<PendingPluginAiWorker, String>
where
    F: FnOnce(&PluginAiRequestPreview) -> Result<String, String> + Send + 'static,
{
    let (sender, receiver) = mpsc::channel();
    let worker_preview = preview.clone();
    let dismissed = Arc::new(AtomicBool::new(false));
    let join = thread::Builder::new()
        .name("wide-plugin-local-ai".into())
        .spawn(move || {
            let result = request(&worker_preview);
            let _ = sender.send(PluginAiCompletion {
                preview: worker_preview,
                result,
            });
        })
        .map_err(|error| format!("could not start local AI request: {error}"))?;
    Ok(PendingPluginAiWorker {
        receiver,
        join: Some(join),
        dismissed,
    })
}
