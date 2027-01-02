//! Review and application of external plugin proposals.
//!
//! Plugins return validated proposals; this UI workflow previews and applies
//! them through the existing application services and undo mechanisms.

use crate::{
    AppState, OutlineDestination, OutlineRow, Workspace, character_workspace_selected_id,
    editor_position_byte, editor_position_from_byte, focused_outline_row,
    outline_row_selection_key, outline_rows_for_pane,
};
use crossterm::event::{KeyCode, KeyEvent};
use story_app::WriterApp;

impl AppState {
    pub(super) fn handle_plugin_proposal_preview_key(
        &mut self,
        key: KeyEvent,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(preview) = self.plugin_proposal_state.take_proposal() else {
            return Ok(());
        };
        match key.code {
            KeyCode::Esc => {
                self.help_panel = None;
                self.message = "Rejected plugin proposal · manuscript unchanged".into();
            }
            KeyCode::Enter => {
                let project_id = self.app.get_project()?.id.to_string();
                let (cache_instance, cache_revision) = self.app.cache_revision();
                let project_revision = format!("{cache_instance}:{cache_revision}");
                let current_buffer_id = self.focused_registered_buffer_identity();
                let current_buffer = self.editor.get_buffer(&preview.buffer_id);
                let current_text = current_buffer.map(|buffer| buffer.lines().join("\n"));
                let current_revision = current_buffer.map(|buffer| buffer.revision);
                let current_selection_range = current_buffer
                    .and_then(|buffer| {
                        self.selection_bounds()
                            .map(|(start, end)| (buffer, start, end))
                    })
                    .map(|(buffer, start, end)| {
                        (
                            editor_position_byte(buffer.lines(), start.0, start.1),
                            editor_position_byte(buffer.lines(), end.0, end.1),
                        )
                    });
                let target_is_current = project_id == preview.project_id
                    && project_revision == preview.project_revision
                    && current_buffer_id == Some(preview.buffer_id.as_str())
                    && current_revision == Some(preview.buffer_revision)
                    && current_text.as_deref() == Some(preview.source.as_str())
                    && self.cursor == preview.cursor
                    && current_selection_range == preview.replace_range;
                if !target_is_current {
                    self.help_panel = None;
                    self.message = "Plugin proposal expired because its project, buffer, revision or cursor changed; manuscript unchanged".into();
                    return Ok(());
                }
                self.help_panel = None;
                if let Some((start_byte, end_byte)) = preview.replace_range {
                    let (Some(start), Some(end)) = (
                        editor_position_from_byte(&preview.source, start_byte),
                        editor_position_from_byte(&preview.source, end_byte),
                    ) else {
                        self.message = "Plugin proposal has an invalid UTF-8 replacement range; manuscript unchanged".into();
                        return Ok(());
                    };
                    self.editor_selection = Some(start);
                    self.cursor = end;
                    self.insert_text_undoably(
                        &preview.text,
                        "Applied plugin replacement · Undo available",
                    );
                } else {
                    let Some(position) =
                        editor_position_from_byte(&preview.source, preview.byte_offset)
                    else {
                        self.message = "Plugin proposal has an invalid UTF-8 insertion point; manuscript unchanged".into();
                        return Ok(());
                    };
                    self.cursor = position;
                    self.insert_text_undoably(
                        &preview.text,
                        "Applied plugin insertion · Undo available",
                    );
                }
            }
            _ => {
                self.plugin_proposal_state.set_proposal(preview);
                return Ok(());
            }
        }
        Ok(())
    }
    pub(super) fn handle_plugin_character_proposal_preview_key(
        &mut self,
        key: KeyEvent,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(preview) = self.plugin_proposal_state.take_character_creation() else {
            return Ok(());
        };
        match key.code {
            KeyCode::Esc => {
                self.help_panel = None;
                self.message = "Rejected plugin Character proposal · project unchanged".into();
            }
            KeyCode::Enter => {
                let project_id = self.app.get_project()?.id.to_string();
                let (cache_instance, cache_revision) = self.app.cache_revision();
                let current_revision = format!("{cache_instance}:{cache_revision}");
                if project_id != preview.project_id || current_revision != preview.project_revision
                {
                    self.help_panel = None;
                    self.message = "Plugin Character proposal expired because the project changed; project unchanged".into();
                    return Ok(());
                }
                self.help_panel = None;
                let names = preview
                    .characters
                    .iter()
                    .map(|character| character.full_name.as_str())
                    .collect::<Vec<_>>();
                self.app
                    .create_character_records_from_plugin(&preview.characters)?;
                self.message = if names.len() == 1 {
                    format!(
                        "Created {} through {} · Undo available",
                        names[0], preview.plugin_name
                    )
                } else {
                    format!(
                        "Created {} Characters through {} · Undo available",
                        names.len(),
                        preview.plugin_name
                    )
                };
            }
            _ => {
                self.plugin_proposal_state.set_character_creation(preview);
                return Ok(());
            }
        }
        Ok(())
    }
    pub(super) fn handle_plugin_character_update_preview_key(
        &mut self,
        key: KeyEvent,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(preview) = self.plugin_proposal_state.take_character_update() else {
            return Ok(());
        };
        match key.code {
            KeyCode::Esc => {
                self.help_panel = None;
                self.message = "Rejected plugin Character update · project unchanged".into();
            }
            KeyCode::Enter => {
                let project_id = self.app.get_project()?.id.to_string();
                let (cache_instance, cache_revision) = self.app.cache_revision();
                if project_id != preview.project_id
                    || format!("{cache_instance}:{cache_revision}") != preview.project_revision
                    || self.app.get_character(preview.before.id).is_err()
                {
                    self.help_panel = None;
                    self.message = "Plugin Character update expired because the project or target changed; project unchanged".into();
                    return Ok(());
                }
                self.help_panel = None;
                self.app
                    .update_character_from_plugin(preview.before.id, &preview.fields)?;
                self.message = format!(
                    "Updated {} through {} · Undo available",
                    preview.after.full_name, preview.plugin_name
                );
            }
            _ => {
                self.plugin_proposal_state.set_character_update(preview);
                return Ok(());
            }
        }
        Ok(())
    }
    pub(super) fn handle_plugin_custom_metadata_preview_key(
        &mut self,
        key: KeyEvent,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(preview) = self.plugin_proposal_state.take_custom_metadata() else {
            return Ok(());
        };
        match key.code {
            KeyCode::Esc => {
                self.help_panel = None;
                self.message = "Rejected plugin metadata update · project unchanged".into();
            }
            KeyCode::Enter => {
                let project_id = self.app.get_project()?.id.to_string();
                let (cache_instance, cache_revision) = self.app.cache_revision();
                let current = self.app.preview_plugin_custom_metadata(
                    preview.owner,
                    preview.definition.id,
                    preview.after.clone(),
                );
                if project_id != preview.project_id
                    || format!("{cache_instance}:{cache_revision}") != preview.project_revision
                    || selected_plugin_metadata_owner(self) != Some(preview.owner)
                    || match &current {
                        Err(_) => true,
                        Ok((definition, before, _)) => {
                            definition != &preview.definition || before != &preview.before
                        }
                    }
                {
                    self.help_panel = None;
                    self.message = "Plugin metadata update expired because the project, selection, definition or value changed; project unchanged".into();
                    return Ok(());
                }
                self.help_panel = None;
                self.app.set_custom_metadata_from_plugin(
                    preview.owner,
                    preview.definition.id,
                    preview.after,
                )?;
                self.message = format!(
                    "Updated {} through {} · Undo available",
                    preview.definition.name, preview.plugin_name
                );
            }
            _ => {
                self.plugin_proposal_state.set_custom_metadata(preview);
                return Ok(());
            }
        }
        Ok(())
    }
    pub(super) fn handle_plugin_character_association_preview_key(
        &mut self,
        key: KeyEvent,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(preview) = self.plugin_proposal_state.take_character_association() else {
            return Ok(());
        };
        match key.code {
            KeyCode::Esc => {
                self.help_panel = None;
                self.message = "Rejected plugin association · project unchanged".into();
            }
            KeyCode::Enter => {
                let project_id = self.app.get_project()?.id.to_string();
                let (cache_instance, cache_revision) = self.app.cache_revision();
                let current_revision = format!("{cache_instance}:{cache_revision}");
                if project_id != preview.project_id
                    || current_revision != preview.project_revision
                    || self.app.get_scene(preview.scene_id).is_err()
                    || preview
                        .characters
                        .iter()
                        .any(|(character_id, _)| self.app.get_character(*character_id).is_err())
                {
                    self.help_panel = None;
                    self.message = "Plugin association expired because its project, Scene or Character changed; project unchanged".into();
                    return Ok(());
                }
                self.help_panel = None;
                self.app.associate_characters_from_plugin(
                    preview.scene_id,
                    &preview
                        .characters
                        .iter()
                        .map(|(id, _)| *id)
                        .collect::<Vec<_>>(),
                )?;
                self.message = if preview.characters.len() == 1 {
                    format!(
                        "Associated {} with Scene {} through {} · Undo available",
                        preview.characters[0].1, preview.scene_title, preview.plugin_name
                    )
                } else {
                    format!(
                        "Associated {} Characters with Scene {} through {} · Undo available",
                        preview.characters.len(),
                        preview.scene_title,
                        preview.plugin_name
                    )
                };
            }
            _ => {
                self.plugin_proposal_state
                    .set_character_association(preview);
                return Ok(());
            }
        }
        Ok(())
    }
    pub(super) fn handle_plugin_outline_proposal_preview_key(
        &mut self,
        key: KeyEvent,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(preview) = self.plugin_proposal_state.take_outline_creation() else {
            return Ok(());
        };
        match key.code {
            KeyCode::Esc => {
                self.help_panel = None;
                self.message = "Rejected plugin outline proposal · project unchanged".into();
            }
            KeyCode::Enter => {
                let project_id = self.app.get_project()?.id.to_string();
                let (cache_instance, cache_revision) = self.app.cache_revision();
                let current_revision = format!("{cache_instance}:{cache_revision}");
                let current_parent = plugin_outline_parent(self).map(|(_, parent_id)| parent_id);
                if project_id != preview.project_id
                    || current_revision != preview.project_revision
                    || current_parent.ok().as_deref() != Some(preview.parent_id.as_str())
                {
                    self.help_panel = None;
                    self.message = "Plugin outline proposal expired because its project, revision or selected parent changed; project unchanged".into();
                    return Ok(());
                }
                for (kind, _, _) in &preview.items {
                    validate_plugin_outline_child(self, preview.parent, *kind)?;
                }
                self.help_panel = None;
                let created = self.app.create_mixed_structural_nodes_batch_under_outline(
                    preview.parent,
                    &preview.items,
                    preview.position,
                )?;
                if !created.is_empty() {
                    self.message = if created.len() == 1 {
                        format!(
                            "Created {} through {} · Undo available",
                            preview.items[0].1, preview.plugin_name
                        )
                    } else {
                        format!(
                            "Created {} outline items through {} · Undo available",
                            created.len(),
                            preview.plugin_name
                        )
                    };
                }
            }
            _ => {
                self.plugin_proposal_state.set_outline_creation(preview);
                return Ok(());
            }
        }
        Ok(())
    }
    pub(super) fn handle_plugin_outline_move_preview_key(
        &mut self,
        key: KeyEvent,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(preview) = self.plugin_proposal_state.take_outline_movement() else {
            return Ok(());
        };
        match key.code {
            KeyCode::Esc => {
                self.help_panel = None;
                self.message = if preview.direction.starts_with("convert-to-") {
                    "Rejected plugin Outline conversion · project unchanged".into()
                } else if preview.direction == "duplicate" {
                    "Rejected plugin Outline duplication · project unchanged".into()
                } else {
                    "Rejected plugin Outline movement · project unchanged".into()
                };
            }
            KeyCode::Enter => {
                let project_id = self.app.get_project()?.id.to_string();
                let (cache_instance, cache_revision) = self.app.cache_revision();
                let current_revision = format!("{cache_instance}:{cache_revision}");
                let current_item = focused_outline_row(self)
                    .as_ref()
                    .map(outline_row_selection_key);
                if project_id != preview.project_id
                    || current_revision != preview.project_revision
                    || current_item.as_deref() != Some(preview.item_id.as_str())
                {
                    self.help_panel = None;
                    self.message = if preview.direction.starts_with("convert-to-") {
                        "Plugin Outline conversion expired because its project, revision or selection changed · project unchanged".into()
                    } else if preview.direction == "duplicate" {
                        "Plugin Outline duplication expired because its project, revision or selection changed · project unchanged".into()
                    } else {
                        "Plugin Outline movement expired because its project, revision or selection changed · project unchanged".into()
                    };
                    return Ok(());
                }
                let (kind, identity) = preview
                    .item_id
                    .split_once(':')
                    .ok_or("plugin Outline selection identity is malformed")?;
                let identity = uuid::Uuid::parse_str(identity)?;
                if preview.direction == "duplicate" {
                    if !matches!(kind, "section" | "chapter") {
                        self.help_panel = None;
                        self.message = "Plugin subtree duplication requires a Section or Chapter · project unchanged".into();
                        return Ok(());
                    }
                    let source = story_storage::OutlineItemIdentity::Structural(
                        story_core::NodeId(identity),
                    );
                    let copied = self.app.duplicate_outline_items(&[source])?;
                    let Some(story_storage::OutlineItemIdentity::Structural(copy_id)) =
                        copied.first().copied()
                    else {
                        self.help_panel = None;
                        self.message =
                            "Plugin subtree duplication did not return a structural copy".into();
                        return Ok(());
                    };
                    let selected_copy = format!("{kind}:{copy_id}");
                    self.help_panel = None;
                    self.refresh()?;
                    self.restore_outliner_selection_key(Some(&selected_copy));
                    self.save_session()?;
                    self.message = format!(
                        "Duplicated {} and its subtree through {} · Undo available",
                        preview.item_title, preview.plugin_name
                    );
                    return Ok(());
                }
                if let Some(target_kind) = preview.direction.strip_prefix("convert-to-") {
                    if !matches!(kind, "section" | "chapter") {
                        self.help_panel = None;
                        self.message = "Plugin subtree conversion requires a Section or Chapter · project unchanged".into();
                        return Ok(());
                    }
                    let target = match target_kind {
                        "section" => story_core::NodeKind::Section,
                        "chapter" => story_core::NodeKind::Chapter,
                        _ => {
                            self.help_panel = None;
                            self.message = "Plugin requested an unsupported structural target · project unchanged".into();
                            return Ok(());
                        }
                    };
                    let node_id = story_core::NodeId(identity);
                    self.app.convert_structural_node(node_id, target)?;
                    let selected_target = format!("{target_kind}:{node_id}");
                    self.help_panel = None;
                    self.refresh()?;
                    self.restore_outliner_selection_key(Some(&selected_target));
                    self.save_session()?;
                    self.message = format!(
                        "Converted {} and its subtree to {target_kind} through {} · Undo available",
                        preview.item_title, preview.plugin_name
                    );
                    return Ok(());
                }
                let item = match kind {
                    "section" | "chapter" => {
                        story_storage::OutlineItemIdentity::Structural(story_core::NodeId(identity))
                    }
                    "scene" => {
                        story_storage::OutlineItemIdentity::Scene(story_core::SceneId(identity))
                    }
                    _ => return Err("plugin Outline selection kind is unsupported".into()),
                };
                let moved = self
                    .app
                    .move_outline_selection_one_position(&[item], preview.direction == "later")?;
                self.help_panel = None;
                self.refresh()?;
                self.restore_outliner_selection_key(Some(&preview.item_id));
                if moved == 0 {
                    self.message = format!(
                        "{} is already at that Outline boundary · nothing moved",
                        preview.item_title
                    );
                } else {
                    let destination = match item {
                        story_storage::OutlineItemIdentity::Structural(id) => {
                            let node = self
                                .app
                                .list_structural_nodes()?
                                .into_iter()
                                .find(|node| node.id == id && !node.archived)
                                .ok_or("moved Outline item is no longer available")?;
                            node.parent_scene_id.map_or_else(
                                || {
                                    node.parent_id.map_or(
                                        OutlineDestination::Book,
                                        OutlineDestination::Structural,
                                    )
                                },
                                OutlineDestination::Scene,
                            )
                        }
                        story_storage::OutlineItemIdentity::Scene(id) => {
                            let placement = self
                                .app
                                .list_scene_placement_summaries(false)?
                                .into_iter()
                                .find(|placement| placement.scene_id == id)
                                .ok_or("moved Scene is no longer placed in the Outline")?;
                            placement.parent_scene_id.map_or_else(
                                || {
                                    placement.parent_id.map_or(
                                        OutlineDestination::Book,
                                        OutlineDestination::Structural,
                                    )
                                },
                                OutlineDestination::Scene,
                            )
                        }
                    };
                    self.reveal_outline_destination(destination)?;
                    self.refresh()?;
                    self.restore_outliner_selection_key(Some(&preview.item_id));
                    self.save_session()?;
                    self.message = format!(
                        "Moved {} {} through {} · Undo available",
                        preview.item_title, preview.direction, preview.plugin_name
                    );
                }
            }
            _ => {
                self.plugin_proposal_state.set_outline_movement(preview);
                return Ok(());
            }
        }
        Ok(())
    }
    pub(super) fn handle_plugin_relationship_proposal_preview_key(
        &mut self,
        key: KeyEvent,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(preview) = self.plugin_proposal_state.take_relationships() else {
            return Ok(());
        };
        match key.code {
            KeyCode::Esc => {
                self.help_panel = None;
                self.message = "Rejected plugin Character relationship · project unchanged".into();
            }
            KeyCode::Enter => {
                let project_id = self.app.get_project()?.id.to_string();
                let (cache_instance, cache_revision) = self.app.cache_revision();
                if project_id != preview.project_id
                    || preview.project_revision != format!("{cache_instance}:{cache_revision}")
                    || preview.relationships.iter().any(|(relationship, _, _)| {
                        self.app
                            .get_character(relationship.source_character_id)
                            .is_err()
                            || self
                                .app
                                .get_character(relationship.target_character_id)
                                .is_err()
                    })
                {
                    self.help_panel = None;
                    self.message = "Plugin Character relationship expired because its project or Characters changed; project unchanged".into();
                    return Ok(());
                }
                self.help_panel = None;
                self.app.set_character_relationships_from_plugin(
                    &preview
                        .relationships
                        .iter()
                        .map(|(relationship, _, _)| relationship.clone())
                        .collect::<Vec<_>>(),
                )?;
                self.message = if preview.relationships.len() == 1 {
                    let (_, source_name, target_name) = &preview.relationships[0];
                    format!(
                        "Updated {source_name} → {target_name} relationship through {} · Undo available",
                        preview.plugin_name
                    )
                } else {
                    format!(
                        "Updated {} relationships through {} · Undo available",
                        preview.relationships.len(),
                        preview.plugin_name
                    )
                };
            }
            _ => {
                self.plugin_proposal_state.set_relationships(preview);
                return Ok(());
            }
        }
        Ok(())
    }
    pub(super) fn handle_plugin_ai_request_preview_key(
        &mut self,
        key: KeyEvent,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(preview) = self.plugin_proposal_state.take_ai_request() else {
            return Ok(());
        };
        match key.code {
            KeyCode::Esc => {
                self.help_panel = None;
                self.message = "Cancelled plugin AI request · no source was sent".into();
            }
            KeyCode::Enter => {
                self.help_panel = None;
                self.plugin_proposal_state.set_pending_ai_request(preview);
                self.message =
                    "Requesting author-approved inference from local Ollama · continue authoring · Esc dismisses result".into();
            }
            _ => {
                self.plugin_proposal_state.set_ai_request(preview);
                return Ok(());
            }
        }
        Ok(())
    }
}

pub(super) fn plugin_character_from_proposal(
    name: &str,
    fields: &std::collections::BTreeMap<String, serde_json::Value>,
) -> Result<story_core::Character, Box<dyn std::error::Error>> {
    let text = |key: &str, default: &str| -> Result<String, Box<dyn std::error::Error>> {
        match fields.get(key) {
            None => Ok(default.to_owned()),
            Some(value) => value
                .as_str()
                .map(str::to_owned)
                .ok_or_else(|| format!("plugin Character field '{key}' must be text").into()),
        }
    };
    let aliases = fields
        .get("aliases")
        .map(|value| serde_json::from_value::<Vec<String>>(value.clone()))
        .transpose()?
        .unwrap_or_default();
    let primary_plotline_id = match fields.get("primary_plotline_id") {
        None | Some(serde_json::Value::Null) => None,
        Some(value) => {
            let id = value
                .as_str()
                .ok_or("primary_plotline_id must be a UUID or null")?;
            Some(story_core::PlotlineId(uuid::Uuid::parse_str(id)?))
        }
    };
    Ok(story_core::Character {
        id: story_core::CharacterId::new(),
        full_name: name.trim().to_owned(),
        preferred_name: text("preferred_name", name)?.trim().to_owned(),
        aliases,
        description: text("description", "")?,
        background: text("background", "")?,
        goals: text("goals", "")?,
        motivations: text("motivations", "")?,
        secrets: text("secrets", "")?,
        internal_conflict: text("internal_conflict", "")?,
        external_conflict: text("external_conflict", "")?,
        status: text("status", "active")?,
        role: text("role", "supporting")?,
        public_mask: text("public_mask", "")?,
        vulnerability: text("vulnerability", "")?,
        moral_boundary: text("moral_boundary", "")?,
        notes: text("notes", "")?,
        primary_plotline_id,
    })
}

pub(super) fn resolve_local_ai_model<'a>(
    configured: Option<&'a str>,
    requested: &'a str,
) -> String {
    configured.unwrap_or(requested).to_owned()
}

pub(super) fn selected_plugin_metadata_owner(
    state: &AppState,
) -> Option<story_core::CustomFieldOwner> {
    let pane = state.focused_registered_pane()?;
    match pane.workspace {
        Workspace::Characters => character_workspace_selected_id(state, pane, pane.selected)
            .map(story_core::CustomFieldOwner::Character),
        Workspace::Outline => match outline_rows_for_pane(state, pane).get(pane.selected)? {
            OutlineRow::Book(id) => Some(story_core::CustomFieldOwner::Book(*id)),
            OutlineRow::Section { id, .. } => Some(story_core::CustomFieldOwner::Section(*id)),
            OutlineRow::Chapter { id, .. } => Some(story_core::CustomFieldOwner::Chapter(*id)),
            OutlineRow::Scene(id) => Some(story_core::CustomFieldOwner::Scene(*id)),
            OutlineRow::ContentUnit(_) => None,
        },
        Workspace::Editor => state
            .scene_id_for_pane(pane.id())
            .map(story_core::CustomFieldOwner::Scene),
        _ => None,
    }
}

pub(super) fn plugin_outline_parent(
    state: &AppState,
) -> Result<(story_storage::OutlineParent, String), Box<dyn std::error::Error>> {
    let pane = state
        .focused_registered_pane()
        .ok_or("focus an Outline pane before running this plugin command")?;
    if pane.workspace != Workspace::Outline {
        return Err("focus the Outline pane before running this plugin command".into());
    }
    match outline_rows_for_pane(state, pane).get(pane.selected) {
        Some(OutlineRow::Book(_)) => Ok((story_storage::OutlineParent::Book, "book".into())),
        Some(OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. }) => Ok((
            story_storage::OutlineParent::Structural(*id),
            id.to_string(),
        )),
        _ => Err(
            "select the Book, a Section, or a Chapter as the parent for the proposed outline item"
                .into(),
        ),
    }
}

pub(super) fn validate_plugin_outline_child(
    state: &AppState,
    parent: story_storage::OutlineParent,
    child: story_core::NodeKind,
) -> Result<(), Box<dyn std::error::Error>> {
    let valid = match parent {
        story_storage::OutlineParent::Book => {
            matches!(
                child,
                story_core::NodeKind::Section | story_core::NodeKind::Chapter
            )
        }
        story_storage::OutlineParent::Structural(parent_id) => {
            let parent = state
                .app
                .list_structural_nodes()?
                .into_iter()
                .find(|item| item.id == parent_id && !item.archived)
                .ok_or("selected structural parent is no longer available")?;
            match parent.kind.as_str() {
                "section" => matches!(
                    child,
                    story_core::NodeKind::Section | story_core::NodeKind::Chapter
                ),
                "chapter" => child == story_core::NodeKind::Section,
                _ => false,
            }
        }
        story_storage::OutlineParent::Scene(_) => false,
    };
    if valid {
        Ok(())
    } else {
        Err("the proposed item would violate the approved Book/Section/Chapter hierarchy".into())
    }
}

pub(super) fn load_proposal_review_rows(
    app: &WriterApp,
) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let mut rows = Vec::new();
    for file in app.list_extraction_proposal_files()? {
        let (bytes, _) = app.load_extraction_proposal_file(&file)?;
        let proposal: story_ollama::ProvisionalExtraction = serde_json::from_slice(&bytes)?;
        rows.push(format!(
            "{} · {} {}",
            file.display(),
            proposal.source_kind,
            proposal.source_id
        ));
        for (index, claim) in proposal.claims.iter().enumerate() {
            let status = if claim.approved {
                "approved"
            } else if claim.dismissed {
                "dismissed"
            } else {
                "provisional"
            };
            rows.push(format!(
                "  [{index}] {status}: {} · {} — {}; evidence: {}",
                claim.claim.kind, claim.claim.name, claim.claim.claim, claim.claim.evidence_quote
            ));
        }
    }
    Ok(rows)
}

impl AppState {
    /// Dispatches proposal creation, review and approved-knowledge commands.
    pub(super) fn handle_legacy_proposal_command(
        &mut self,
        cmd: &str,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        let state = self;
        if let Some(rest) = cmd.strip_prefix("extract ") {
            let mut args = rest.split_whitespace();
            let source_kind = args
                .next()
                .ok_or("use extract <scene|reading> <UUID> <model> [endpoint]")?;
            let source_id = args.next().ok_or("missing source UUID")?;
            let model = args.next().ok_or("missing Ollama model")?;
            let endpoint = args.next().unwrap_or("http://localhost:11434");
            let proposal =
                state
                    .app
                    .extract_with_ollama(source_kind, source_id, model, endpoint)?;
            let filename = format!(
                "{source_kind}-{source_id}-{}-{}.json",
                &proposal.source_fingerprint[..16],
                story_core::QueryId::new()
            );
            let target = state
                .app
                .save_extraction_proposal(&filename, &serde_json::to_vec_pretty(&proposal)?)?;
            state.message = format!("Saved unapproved extraction: {}", target.display());
        } else if let Some(rest) = cmd.strip_prefix("approve ") {
            let (file, index) = rest
                .rsplit_once(' ')
                .ok_or("use approve <proposal-json-path> <claim-index>")?;
            let index: usize = index.parse()?;
            let file = std::path::PathBuf::from(file);
            let (original, fingerprint) = state.app.load_extraction_proposal_file(&file)?;
            let mut proposal: story_ollama::ProvisionalExtraction =
                serde_json::from_slice(&original)?;
            proposal
                .claims
                .get(index)
                .ok_or("claim index is out of range")?;
            let id = state.app.approve_extraction_claim(&proposal, index)?;
            proposal.claims[index].approved = true;
            state.app.update_extraction_proposal_file(
                &file,
                &fingerprint,
                &serde_json::to_vec_pretty(&proposal)?,
            )?;
            if state.proposal_review_active {
                state.proposal_review_rows = load_proposal_review_rows(&state.app)?;
            }
            state.workspace = Workspace::StoryBible;
            state.selected = state.app.list_characters()?.len()
                + state.app.list_locations()?.len()
                + state.app.list_plotlines()?.len()
                + state.app.list_events()?.len()
                + state
                    .app
                    .list_approved_knowledge_claims()?
                    .iter()
                    .position(|claim| claim.id == id)
                    .unwrap_or(0);
            state.message = format!("Approved claim {index} as evidence-linked knowledge {id}");
        } else if let Some(rest) = cmd.strip_prefix("dismiss ") {
            let (file, index) = rest
                .rsplit_once(' ')
                .ok_or("use dismiss <proposal-json-path> <claim-index>")?;
            let index: usize = index.parse()?;
            let file = std::path::PathBuf::from(file);
            let (original, fingerprint) = state.app.load_extraction_proposal_file(&file)?;
            let mut proposal: story_ollama::ProvisionalExtraction =
                serde_json::from_slice(&original)?;
            state.app.dismiss_extraction_claim(&mut proposal, index)?;
            state.app.update_extraction_proposal_file(
                &file,
                &fingerprint,
                &serde_json::to_vec_pretty(&proposal)?,
            )?;
            if state.proposal_review_active {
                state.proposal_review_rows = load_proposal_review_rows(&state.app)?;
            }
            state.message = format!("Dismissed provisional claim {index}; evidence retained");
        } else if cmd == "proposals" {
            state.switch(Workspace::Research);
            state.proposal_review_rows = load_proposal_review_rows(&state.app)?;
            state.proposal_review_active = true;
            state.proposal_review_index = 0;
            state.message = if state.proposal_review_rows.is_empty() {
                "No extraction proposals".into()
            } else {
                "Provisional extraction review; evidence and status are shown per claim".into()
            };
        } else if cmd == "knowledge" {
            state.workspace = Workspace::StoryBible;
            state.selected = state.app.list_characters()?.len()
                + state.app.list_locations()?.len()
                + state.app.list_plotlines()?.len()
                + state.app.list_events()?.len();
            state.message = format!(
                "{} approved evidence-linked knowledge claims",
                state.app.list_approved_knowledge_claims()?.len()
            );
        } else {
            return Ok(false);
        }
        Ok(true)
    }
}
