//! Capture of author context and construction of versioned plugin requests.
//!
//! This module snapshots buffer/project identity and revisions before plugin
//! execution. Workers and response handling live in `plugin_runtime`.

use crate::plugin_proposals::{plugin_outline_parent, selected_plugin_metadata_owner};
use crate::plugin_runtime::{
    CapturedPluginBuffer, PendingPluginInvocation, PreparedExternalPluginInvocation,
};
use crate::{
    AppState, OutlineRow, Workspace, character_workspace_selected_id, editor_position_byte,
    outline_row_selection_key, outline_rows_for_pane,
};
use story_plugin_host::{HOST_API_VERSION, IsolationMode, PluginInvocation, ScopedContext};

pub(super) fn capture_plugin_buffer(
    state: &AppState,
    request: &PendingPluginInvocation,
) -> Result<Option<CapturedPluginBuffer>, Box<dyn std::error::Error>> {
    if request.requires.is_empty() {
        return Ok(None);
    }
    let insertion = request
        .requires
        .iter()
        .any(|capability| capability == "manuscript.insert");
    let replacement = request
        .requires
        .iter()
        .any(|capability| capability == "manuscript.replace");
    let reads_selection = request
        .requires
        .iter()
        .any(|capability| capability == "selection.read");
    if request.requires.iter().any(|capability| {
        !matches!(
            capability.as_str(),
            "manuscript.insert"
                | "manuscript.replace"
                | "selection.read"
                | "character.read"
                | "character.create"
                | "character.update"
                | "metadata.read"
                | "metadata.write"
                | "association.create"
                | "outline.create"
                | "outline.move"
                | "outline.duplicate"
                | "outline.convert"
                | "character.relationship.read"
                | "character.relationship.write"
                | "scene.read"
                | "outline.read"
                | "plotline.read"
                | "ai.generate"
        )
    }) {
        return Err("plugin requested a capability not yet supported by the WIDE host".into());
    }
    if !insertion && !replacement && !reads_selection {
        return Ok(None);
    }
    if replacement && !reads_selection {
        return Err("manuscript.replace requires the separate selection.read capability".into());
    }
    let selection_text = if reads_selection {
        Some(
            state
                .selected_text()
                .filter(|text| !text.is_empty())
                .ok_or("select manuscript text before running this plugin")?,
        )
    } else {
        None
    };
    if insertion && state.selected_text().is_some() {
        return Err("clear the manuscript selection before running an insertion plugin".into());
    }
    if replacement
        && state
            .focused_registered_pane()
            .and_then(|pane| pane.continuous_edit.as_ref())
            .is_some_and(|context| context.selection_anchor.is_some())
    {
        return Err(
            "plugin replacement currently requires a selection within one manuscript buffer".into(),
        );
    }
    if selection_text
        .as_ref()
        .is_some_and(|selection| selection.len() > 256 * 1024 || selection.contains('\0'))
    {
        return Err("selected text exceeds the plugin context limit or contains NUL".into());
    }
    let buffer_id = state
        .focused_registered_buffer_identity()
        .ok_or("an editable manuscript buffer must be focused for this plugin")?
        .to_owned();
    let buffer = state
        .editor
        .get_buffer(&buffer_id)
        .ok_or("focused manuscript buffer is no longer available")?;
    let source = buffer.lines().join("\n");
    let cursor = state.cursor;
    let byte_offset = editor_position_byte(buffer.lines(), cursor.0, cursor.1);
    if !source.is_char_boundary(byte_offset) {
        return Err("focused manuscript cursor is not at a UTF-8 boundary".into());
    }
    let selection_range = if replacement {
        let ((start_row, start_col), (end_row, end_col)) = state
            .selection_bounds()
            .ok_or("select manuscript text before running a replacement plugin")?;
        let start = editor_position_byte(buffer.lines(), start_row, start_col);
        let end = editor_position_byte(buffer.lines(), end_row, end_col);
        if start >= end || !source.is_char_boundary(start) || !source.is_char_boundary(end) {
            return Err("selected manuscript range is empty or is not on UTF-8 boundaries".into());
        }
        Some((start, end))
    } else {
        None
    };
    let project = state.app.get_project()?;
    let (cache_instance, cache_revision) = state.app.cache_revision();
    Ok(Some(CapturedPluginBuffer {
        project_id: project.id.to_string(),
        project_revision: format!("{cache_instance}:{cache_revision}"),
        buffer_id,
        buffer_revision: buffer.revision,
        byte_offset,
        selection_range,
        cursor,
        source,
        selection_text,
    }))
}

pub(super) fn plugin_context_for_capture(
    captured: Option<&CapturedPluginBuffer>,
    capabilities: &[String],
) -> ScopedContext {
    let Some(captured) = captured else {
        return ScopedContext::default();
    };
    let mut context = ScopedContext::default();
    if capabilities
        .iter()
        .any(|capability| capability == "selection.read")
        && let Some(selection) = &captured.selection_text
    {
        context.values.insert(
            "selected_text".into(),
            serde_json::Value::String(selection.clone()),
        );
    }
    if capabilities
        .iter()
        .any(|capability| capability == "manuscript.insert")
    {
        context.project_id = Some(captured.project_id.clone());
        context.project_revision = Some(captured.project_revision.clone());
        context.buffer_id = Some(captured.buffer_id.clone());
        context.document_revision = Some(captured.buffer_revision.to_string());
        context.values.insert(
            "cursor_byte".into(),
            serde_json::Value::from(captured.byte_offset),
        );
    }
    if capabilities
        .iter()
        .any(|capability| capability == "manuscript.replace")
    {
        context.project_id = Some(captured.project_id.clone());
        context.project_revision = Some(captured.project_revision.clone());
        context.buffer_id = Some(captured.buffer_id.clone());
        context.document_revision = Some(captured.buffer_revision.to_string());
        if let Some((start, end)) = captured.selection_range {
            context.values.insert(
                "selection_start_byte".into(),
                serde_json::Value::from(start),
            );
            context
                .values
                .insert("selection_end_byte".into(), serde_json::Value::from(end));
        }
    }
    context
}

pub(super) fn prepare_external_plugin_invocation(
    state: &mut AppState,
    request: PendingPluginInvocation,
) -> Result<PreparedExternalPluginInvocation, Box<dyn std::error::Error>> {
    if request
        .requires
        .iter()
        .any(|capability| matches!(capability.as_str(), "outline.duplicate" | "outline.convert"))
    {
        // Structural duplicate and conversion services operate on persisted
        // project state. Save dirty buffers before capturing their revision.
        state.save_all_dirty_buffers()?;
    }
    let captured_buffer = capture_plugin_buffer(state, &request)?;
    let host = state.plugin_host.as_ref().ok_or_else(|| {
        state
            .plugin_command_ui
            .host_error()
            .map(str::to_owned)
            .unwrap_or_else(|| "Plugin host is unavailable".into())
    })?;
    let trusted_unsandboxed = host
        .settings(&request.plugin_id)
        .is_some_and(|settings| settings.trusted_unsandboxed);
    let invocation = PluginInvocation {
        api_version: HOST_API_VERSION,
        invocation_id: uuid::Uuid::new_v4().to_string(),
        command_id: request.command_id.clone(),
        parameters: request.parameters.clone(),
        configuration: serde_json::Value::Object(serde_json::Map::new()),
        context: plugin_context_for_capture(captured_buffer.as_ref(), &request.requires),
    };
    let mut invocation = invocation;
    if request.requires.iter().any(|capability| {
        matches!(
            capability.as_str(),
            "character.create" | "character.update" | "metadata.read" | "metadata.write"
        )
    }) {
        let project = state.app.get_project()?;
        let (cache_instance, cache_revision) = state.app.cache_revision();
        invocation.context.project_id = Some(project.id.to_string());
        invocation.context.project_revision = Some(format!("{cache_instance}:{cache_revision}"));
    }
    if request
        .requires
        .iter()
        .any(|capability| capability == "character.update")
    {
        let pane = state
            .focused_registered_pane()
            .ok_or("focus a Character profile before running this plugin command")?;
        if pane.workspace != Workspace::Characters {
            return Err("focus a Character profile before running this plugin command".into());
        }
        let character = character_workspace_selected_id(state, pane, state.selected)
            .ok_or("select a Character profile before running this plugin command")?;
        invocation.context.values.insert(
            "character_id".into(),
            serde_json::Value::String(character.to_string()),
        );
    }
    if request
        .requires
        .iter()
        .any(|capability| matches!(capability.as_str(), "metadata.read" | "metadata.write"))
    {
        let owner = selected_plugin_metadata_owner(state).ok_or(
            "focus a Book, Section, Chapter, Scene or Character before using this metadata plugin",
        )?;
        let (owner_kind, owner_id) = match owner {
            story_core::CustomFieldOwner::Book(id) => ("book", id.to_string()),
            story_core::CustomFieldOwner::Section(id) => ("section", id.to_string()),
            story_core::CustomFieldOwner::Chapter(id) => ("chapter", id.to_string()),
            story_core::CustomFieldOwner::Scene(id) => ("scene", id.to_string()),
            story_core::CustomFieldOwner::Character(id) => ("character", id.to_string()),
        };
        invocation.context.values.insert(
            "metadata_owner_kind".into(),
            serde_json::Value::String(owner_kind.into()),
        );
        invocation.context.values.insert(
            "metadata_owner_id".into(),
            serde_json::Value::String(owner_id),
        );
        if request
            .requires
            .iter()
            .any(|capability| capability == "metadata.read")
        {
            let fields = state.app.custom_field_values_for_owner(owner)?;
            let encoded = serde_json::to_vec(&fields)?;
            if encoded.len() > 192 * 1024 {
                return Err(
                    "selected custom metadata exceeds the 192 KiB plugin context limit".into(),
                );
            }
            invocation
                .context
                .values
                .insert("custom_metadata".into(), serde_json::to_value(fields)?);
        }
    }
    if request
        .requires
        .iter()
        .any(|capability| capability == "association.create")
    {
        let scene_id = state
            .focused_scene_id()
            .ok_or("focus a manuscript Scene before running this plugin command")?;
        let project = state.app.get_project()?;
        let (cache_instance, cache_revision) = state.app.cache_revision();
        invocation.context.project_id = Some(project.id.to_string());
        invocation.context.project_revision = Some(format!("{cache_instance}:{cache_revision}"));
        invocation.context.scene_id = Some(scene_id.to_string());
    }
    if request
        .requires
        .iter()
        .any(|capability| capability == "outline.create")
    {
        let (_, parent_id) = plugin_outline_parent(state)?;
        let project = state.app.get_project()?;
        let (cache_instance, cache_revision) = state.app.cache_revision();
        invocation.context.project_id = Some(project.id.to_string());
        invocation.context.project_revision = Some(format!("{cache_instance}:{cache_revision}"));
        invocation.context.values.insert(
            "outline_parent_id".into(),
            serde_json::Value::String(parent_id),
        );
    }
    if request.requires.iter().any(|capability| {
        matches!(
            capability.as_str(),
            "outline.move" | "outline.duplicate" | "outline.convert"
        )
    }) {
        let pane = state
            .focused_registered_pane()
            .ok_or("focus an Outline pane before running this plugin command")?;
        if pane.workspace != Workspace::Outline {
            return Err("focus an Outline pane before running this plugin command".into());
        }
        let rows = outline_rows_for_pane(state, pane);
        let row = rows
            .get(pane.selected)
            .ok_or("select an Outline item before running this plugin command")?;
        if matches!(row, OutlineRow::Book(_) | OutlineRow::ContentUnit(_)) {
            return Err(
                "select a Section, Chapter, or Scene before running this plugin command".into(),
            );
        }
        if request.requires.iter().any(|capability| {
            matches!(capability.as_str(), "outline.duplicate" | "outline.convert")
        }) && !matches!(row, OutlineRow::Section { .. } | OutlineRow::Chapter { .. })
        {
            return Err(
                "plugin structural operation requires a selected Section or Chapter".into(),
            );
        }
        let project = state.app.get_project()?;
        let (cache_instance, cache_revision) = state.app.cache_revision();
        invocation.context.project_id = Some(project.id.to_string());
        invocation.context.project_revision = Some(format!("{cache_instance}:{cache_revision}"));
        invocation.context.values.insert(
            "outline_selected_item_id".into(),
            serde_json::Value::String(outline_row_selection_key(row)),
        );
    }
    if request
        .requires
        .iter()
        .any(|capability| capability == "character.relationship.write")
    {
        let project = state.app.get_project()?;
        let (cache_instance, cache_revision) = state.app.cache_revision();
        invocation.context.project_id = Some(project.id.to_string());
        invocation.context.project_revision = Some(format!("{cache_instance}:{cache_revision}"));
    }
    if request
        .requires
        .iter()
        .any(|capability| capability == "character.read")
    {
        let project = state.app.get_project()?;
        let (cache_instance, cache_revision) = state.app.cache_revision();
        invocation.context.project_id = Some(project.id.to_string());
        invocation.context.project_revision = Some(format!("{cache_instance}:{cache_revision}"));
        let mut characters = Vec::new();
        for summary in state.app.list_characters()? {
            let character = state.app.get_character(summary.id)?;
            let custom_metadata = state.app.custom_field_values_for_owner(
                story_core::CustomFieldOwner::Character(summary.id),
            )?;
            let mut character_value = serde_json::to_value(character)?;
            character_value["custom_metadata"] = serde_json::to_value(custom_metadata)?;
            characters.push(character_value);
        }
        let character_value = serde_json::to_value(characters)?;
        let encoded_size = serde_json::to_vec(&character_value)?.len();
        if encoded_size > 192 * 1024 {
            return Err("the authorised cast context exceeds the 192 KiB plugin limit; narrow the requested context".into());
        }
        invocation
            .context
            .values
            .insert("characters".into(), character_value);
    }
    if request
        .requires
        .iter()
        .any(|capability| capability == "character.relationship.read")
    {
        let project = state.app.get_project()?;
        let (cache_instance, cache_revision) = state.app.cache_revision();
        invocation.context.project_id = Some(project.id.to_string());
        invocation.context.project_revision = Some(format!("{cache_instance}:{cache_revision}"));
        let relationships = state
            .app
            .list_characters()?
            .into_iter()
            .map(|summary| state.app.character_relationships(summary.id))
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .flatten()
            .collect::<Vec<_>>();
        let relationship_value = serde_json::to_value(relationships)?;
        let encoded_size = serde_json::to_vec(&relationship_value)?.len();
        if encoded_size > 192 * 1024 {
            return Err("the authorised relationship context exceeds the 192 KiB plugin limit; narrow the requested context".into());
        }
        invocation
            .context
            .values
            .insert("relationships".into(), relationship_value);
    }
    if request
        .requires
        .iter()
        .any(|capability| capability == "scene.read")
    {
        let scene_id = state
            .focused_scene_id()
            .ok_or("focus a manuscript Scene before running this plugin command")?;
        let project = state.app.get_project()?;
        let (cache_instance, cache_revision) = state.app.cache_revision();
        let record = state.app.get_scene(scene_id)?;
        let scene = serde_json::json!({
            "scene": record.scene,
            "chapter_id": record.chapter_id,
            "parent_scene_id": record.parent_scene_id,
            "position": record.position,
            "actual_words": record.actual_words,
            "characters": state.app.scene_character_participation(scene_id)?,
            "plotlines": state.app.scene_plotline_links(scene_id)?,
            "events": state.app.scene_event_links(scene_id)?,
            "custom_metadata": state.app.scene_custom_field_values(scene_id)?,
        });
        let encoded_size = serde_json::to_vec(&scene)?.len();
        if encoded_size > 192 * 1024 {
            return Err("the authorised Scene context exceeds the 192 KiB plugin limit".into());
        }
        invocation.context.project_id = Some(project.id.to_string());
        invocation.context.project_revision = Some(format!("{cache_instance}:{cache_revision}"));
        invocation.context.scene_id = Some(scene_id.to_string());
        invocation.context.values.insert("scene".into(), scene);
    }
    if request
        .requires
        .iter()
        .any(|capability| capability == "outline.read")
    {
        let project = state.app.get_project()?;
        let (cache_instance, cache_revision) = state.app.cache_revision();
        let mut items = state
            .app
            .list_structural_nodes()?
            .into_iter()
            .map(|node| {
                let parent = if let Some(parent_scene_id) = node.parent_scene_id {
                    serde_json::json!({"type": "scene", "id": parent_scene_id.to_string()})
                } else if let Some(parent_id) = node.parent_id {
                    serde_json::json!({"type": "structural", "id": parent_id.to_string()})
                } else {
                    serde_json::json!({"type": "book", "id": project.id.to_string()})
                };
                serde_json::json!({
                    "type": "structural",
                    "id": node.id.to_string(),
                    "kind": node.kind,
                    "title": node.title,
                    "synopsis": node.synopsis,
                    "parent": parent,
                    "position": node.position,
                    "planned_words": node.target_words,
                })
            })
            .collect::<Vec<_>>();
        items.extend(state.app.list_scenes(false)?.into_iter().map(|record| {
            let parent = if let Some(parent_scene_id) = record.parent_scene_id {
                serde_json::json!({"type": "scene", "id": parent_scene_id.to_string()})
            } else if let Some(parent_id) = record.chapter_id {
                serde_json::json!({"type": "structural", "id": parent_id.to_string()})
            } else {
                serde_json::json!({"type": "book", "id": project.id.to_string()})
            };
            serde_json::json!({
                "type": "scene",
                "id": record.scene.id.to_string(),
                "title": record.scene.title,
                "synopsis": record.scene.synopsis,
                "status": record.scene.status,
                "purpose": record.scene.purpose,
                "goal": record.scene.goal,
                "outcome": record.scene.outcome,
                "planned_words": record.scene.target_words,
                "actual_words": record.actual_words,
                "pov_character_id": record.scene.pov_character.map(|id| id.to_string()),
                "start_location_id": record.scene.start_location.map(|id| id.to_string()),
                "end_location_id": record.scene.end_location.map(|id| id.to_string()),
                "parent": parent,
                "position": record.position,
            })
        }));
        items.sort_by(|left, right| {
            let key = |item: &serde_json::Value| {
                (
                    item["parent"]["type"]
                        .as_str()
                        .unwrap_or_default()
                        .to_owned(),
                    item["parent"]["id"].as_str().unwrap_or_default().to_owned(),
                    item["position"].as_u64().unwrap_or_default(),
                    item["id"].as_str().unwrap_or_default().to_owned(),
                )
            };
            key(left).cmp(&key(right))
        });
        let outline = serde_json::json!({"schema_version": 1, "items": items});
        if serde_json::to_vec(&outline)?.len() > 192 * 1024 {
            return Err("the authorised outline context exceeds the 192 KiB plugin limit".into());
        }
        invocation.context.project_id = Some(project.id.to_string());
        invocation.context.project_revision = Some(format!("{cache_instance}:{cache_revision}"));
        invocation.context.values.insert("outline".into(), outline);
    }
    if request
        .requires
        .iter()
        .any(|capability| capability == "plotline.read")
    {
        let project = state.app.get_project()?;
        let (cache_instance, cache_revision) = state.app.cache_revision();
        let plotlines = state
            .app
            .list_plotlines()?
            .into_iter()
            .map(|plotline| {
                serde_json::json!({
                    "id": plotline.id.to_string(),
                    "name": plotline.name,
                    "scene_count": plotline.scene_count,
                })
            })
            .collect::<Vec<_>>();
        let context = serde_json::json!({
            "schema_version": 1,
            "plotlines": plotlines,
        });
        if serde_json::to_vec(&context)?.len() > 192 * 1024 {
            return Err("the authorised plotline context exceeds the 192 KiB plugin limit".into());
        }
        invocation.context.project_id = Some(project.id.to_string());
        invocation.context.project_revision = Some(format!("{cache_instance}:{cache_revision}"));
        invocation
            .context
            .values
            .insert("plotlines".into(), context);
    }
    let isolation = if trusted_unsandboxed {
        IsolationMode::TrustedUnsandboxed
    } else {
        IsolationMode::Required
    };

    Ok(PreparedExternalPluginInvocation {
        request,
        captured_buffer,
        invocation,
        isolation,
    })
}
