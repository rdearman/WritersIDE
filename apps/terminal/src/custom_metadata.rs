//! Author-defined metadata editing and definition dialogues.
//!
//! The module owns field-level interaction and validation while persistence
//! remains in the existing application services.

use crate::{
    AppState, CustomFieldDefinitionStage, HelpPanel, OutlineRow, PendingCustomFieldDefinition,
    SceneId, Workspace, character_workspace_selected_id, grapheme_count, outline_rows,
    outline_rows_for_pane, selected_scene_for_workspace,
};

impl AppState {
    pub(super) fn open_scene_custom_field_actions(
        &mut self,
        scene_id: SceneId,
        field: story_core::FieldId,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let (definition, _) = self
            .app
            .scene_custom_field_values(scene_id)?
            .into_iter()
            .find(|(definition, _)| definition.id == field)
            .ok_or("selected custom metadata field is no longer available")?;
        self.custom_metadata_state
            .set_scene_value(Some((scene_id, field)));
        let mut targets = self.selected_scenes.iter().copied().collect::<Vec<_>>();
        if !targets.contains(&scene_id) {
            targets.clear();
            targets.push(scene_id);
        }
        self.custom_metadata_state.set_scene_value_targets(targets);
        let mut lines = vec!["Edit value".into()];
        let is_empty_value = !definition.required
            && matches!(
                definition.field_type,
                story_core::FieldType::Text
                    | story_core::FieldType::LongText
                    | story_core::FieldType::EntityRefs
            );
        if is_empty_value {
            lines.push("Set an empty value".into());
        }
        if !definition.required {
            lines.push("Clear value".into());
        }
        if definition.field_type == story_core::FieldType::Enum {
            lines.push("Edit choices…".into());
        }
        lines.push("Rename field…".into());
        lines.push(
            if definition.required {
                "Make field optional…"
            } else {
                "Require a value…"
            }
            .into(),
        );
        if definition.field_type != story_core::FieldType::EntityRefs {
            lines.push("Set or edit default…".into());
            if definition.default_value.is_some() {
                lines.push("Remove default".into());
            }
        }
        lines.push("Delete field…".into());
        let options = lines.join(" · ");
        self.help_panel = Some(HelpPanel {
            title: "Edit Custom Metadata Value".into(),
            lines,
            scroll: 0,
        });
        self.message = format!("{} · {options}", definition.name);
        Ok(())
    }

    pub(super) fn handle_scene_custom_field_action(
        &mut self,
        selected: usize,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some((scene_id, field_id)) = self.custom_metadata_state.pending_scene_value() else {
            self.message = "Custom metadata selection expired · no value changed".into();
            return Ok(());
        };
        let (definition, _) = self
            .app
            .scene_custom_field_values(scene_id)?
            .into_iter()
            .find(|(definition, _)| definition.id == field_id)
            .ok_or("selected custom metadata field is no longer available")?;
        let empty_option = !definition.required
            && matches!(
                definition.field_type,
                story_core::FieldType::Text
                    | story_core::FieldType::LongText
                    | story_core::FieldType::EntityRefs
            );
        let delete_index = 1
            + usize::from(empty_option)
            + usize::from(!definition.required)
            + usize::from(definition.field_type == story_core::FieldType::Enum)
            + 2
            + usize::from(definition.field_type != story_core::FieldType::EntityRefs)
            + usize::from(
                definition.field_type != story_core::FieldType::EntityRefs
                    && definition.default_value.is_some(),
            );
        if delete_index == selected {
            self.help_panel = Some(HelpPanel {
                title: "Delete Custom Field?".into(),
                lines: vec!["Cancel".into(), "Delete field (recoverable)".into()],
                scroll: 0,
            });
            self.message = format!(
                "Delete {} from all scenes? Values can be restored · Enter chooses · Esc cancels",
                definition.name
            );
            return Ok(());
        }
        if selected == 0 {
            return self.start_scene_custom_field_edit(scene_id, definition);
        }
        let is_empty_value = !definition.required
            && matches!(
                definition.field_type,
                story_core::FieldType::Text
                    | story_core::FieldType::LongText
                    | story_core::FieldType::EntityRefs
            );
        let empty_value_index = is_empty_value.then_some(1);
        let clear_value_index = (!definition.required).then_some(1 + usize::from(is_empty_value));
        let mut next_index = clear_value_index
            .map(|index| index + 1)
            .unwrap_or(1 + usize::from(is_empty_value));
        let choices_index = (definition.field_type == story_core::FieldType::Enum).then(|| {
            let index = next_index;
            next_index += 1;
            index
        });
        if choices_index == Some(selected) {
            self.start_scene_custom_field_choices_edit(scene_id, definition);
            return Ok(());
        }
        if selected == next_index {
            self.start_scene_custom_field_rename(scene_id, definition);
            return Ok(());
        }
        if selected == next_index + 1 {
            let required = !definition.required;
            if let Err(error) = self.app.update_custom_field_required(field_id, required) {
                self.open_scene_custom_field_actions(scene_id, field_id)?;
                self.message = format!("Field requirement was not changed: {error}");
                return Ok(());
            }
            self.custom_metadata_state.clear_scene_value();
            self.help_panel = None;
            self.refresh()?;
            self.select_scene_in_current_outliner(scene_id);
            self.message = if required {
                format!("{} now requires a value", definition.name)
            } else {
                format!("{} is now optional", definition.name)
            };
            return Ok(());
        }
        if definition.field_type != story_core::FieldType::EntityRefs && selected == next_index + 2
        {
            self.start_scene_custom_field_default_edit(scene_id, definition);
            return Ok(());
        }
        if definition.default_value.is_some()
            && definition.field_type != story_core::FieldType::EntityRefs
            && selected == next_index + 3
        {
            if let Err(error) = self.app.update_custom_field_default(field_id, None) {
                self.open_scene_custom_field_actions(scene_id, field_id)?;
                self.message = format!("Default for {} was not removed: {error}", definition.name);
                return Ok(());
            }
            self.custom_metadata_state.clear_scene_value();
            self.help_panel = None;
            self.refresh()?;
            self.select_scene_in_current_outliner(scene_id);
            self.message = format!(
                "Removed default for {}; existing scene values were left unchanged",
                definition.name
            );
            return Ok(());
        }
        if definition.required && selected > 0 {
            self.message = format!("{} is required · value unchanged", definition.name);
            return Ok(());
        }
        if empty_value_index == Some(selected) {
            let value = match definition.field_type {
                story_core::FieldType::Text | story_core::FieldType::LongText => {
                    story_core::FieldValue::Text(String::new())
                }
                story_core::FieldType::EntityRefs => story_core::FieldValue::EntityRefs(Vec::new()),
                _ => unreachable!(),
            };
            let targets = if self.custom_metadata_state.scene_value_targets().is_empty() {
                vec![scene_id]
            } else {
                self.custom_metadata_state.scene_value_targets().to_vec()
            };
            self.app
                .set_custom_field_for_scenes(&targets, field_id, &value)?;
            self.custom_metadata_state.clear_scene_value();
            self.custom_metadata_state.clear_scene_value_targets();
            self.help_panel = None;
            self.refresh()?;
            self.select_scene_in_current_outliner(scene_id);
            self.message = if targets.len() == 1 {
                format!("{} set to an empty value", definition.name)
            } else {
                format!(
                    "{} set to an empty value for {} selected scenes",
                    definition.name,
                    targets.len()
                )
            };
            return Ok(());
        }
        if clear_value_index == Some(selected) {
            let targets = if self.custom_metadata_state.scene_value_targets().is_empty() {
                vec![scene_id]
            } else {
                self.custom_metadata_state.scene_value_targets().to_vec()
            };
            self.app.clear_custom_field_for_scenes(&targets, field_id)?;
            self.custom_metadata_state.clear_scene_value();
            self.custom_metadata_state.clear_scene_value_targets();
            self.help_panel = None;
            self.refresh()?;
            self.select_scene_in_current_outliner(scene_id);
            self.message = if targets.len() == 1 {
                format!("{} value cleared", definition.name)
            } else {
                format!(
                    "{} value cleared for {} selected scenes",
                    definition.name,
                    targets.len()
                )
            };
            return Ok(());
        }
        self.message = "No custom metadata action selected · value unchanged".into();
        Ok(())
    }

    pub(super) fn start_scene_custom_field_default_edit(
        &mut self,
        scene_id: SceneId,
        definition: story_core::CustomFieldDefinition,
    ) {
        self.custom_metadata_state
            .set_pending(PendingCustomFieldDefinition {
                scene_id,
                owner: Some(story_core::CustomFieldOwner::Scene(scene_id)),
                applicable_owners: None,
                field_id: Some(definition.id),
                field_type: Some(definition.field_type),
                name: Some(definition.name.clone()),
                enum_values: definition.enum_values.clone(),
                reference_kind: definition.reference_kind.clone(),
                stage: CustomFieldDefinitionStage::EditDefault,
            });
        self.help_panel = None;
        self.mode = Some('D');
        self.prompt =
            custom_field_prompt_value(self, &definition, definition.default_value.clone());
        self.prompt_cursor = grapheme_count(&self.prompt);
        self.prompt_selection_anchor = None;
        self.message = format!(
            "Set default for {} · Enter saves · Esc cancels; existing scene values stay unchanged",
            definition.name
        );
    }

    pub(super) fn start_scene_custom_field_edit(
        &mut self,
        scene_id: SceneId,
        definition: story_core::CustomFieldDefinition,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let value = self
            .app
            .scene_custom_field_values(scene_id)?
            .into_iter()
            .find(|(field, _)| field.id == definition.id)
            .and_then(|(_, value)| value);
        self.custom_metadata_state
            .set_scene_value(Some((scene_id, definition.id)));
        self.help_panel = None;
        self.prompt = custom_field_prompt_value(self, &definition, value.clone());
        if definition.field_type == story_core::FieldType::LongText {
            self.mode = Some('Y');
            self.prompt_cursor = grapheme_count(&self.prompt);
            self.prompt_selection_anchor = None;
            self.message = format!(
                "Edit {} · Enter new paragraph · Ctrl+S saves · Esc cancels",
                definition.name
            );
            return Ok(());
        }
        self.mode = Some('E');
        let instructions = match definition.field_type {
            story_core::FieldType::Integer => "enter a whole number",
            story_core::FieldType::Decimal => "enter a finite decimal number",
            story_core::FieldType::Boolean => "enter yes or no",
            story_core::FieldType::DateTime => "enter an RFC 3339 date and time",
            story_core::FieldType::Enum => "replace with one of the listed choices",
            story_core::FieldType::EntityRef => "enter the exact linked-record name, not an ID",
            story_core::FieldType::EntityRefs => {
                "enter linked-record names separated by semicolons, not IDs"
            }
            story_core::FieldType::Text | story_core::FieldType::LongText => {
                "Enter saves · blank is an empty value"
            }
        };
        let enum_options = if definition.field_type == story_core::FieldType::Enum {
            format!(" · choices: {}", definition.enum_values.join(", "))
        } else {
            String::new()
        };
        self.message = format!(
            "Edit {} · {instructions}{enum_options} · Enter saves · Esc cancels",
            definition.name,
        );
        Ok(())
    }

    pub(super) fn save_pending_long_custom_field(
        &mut self,
        text: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some((scene_id, field_id)) = self.custom_metadata_state.pending_scene_value() else {
            return Err("custom metadata editor expired".into());
        };
        let definition = self
            .app
            .scene_custom_field_values(scene_id)?
            .into_iter()
            .find(|(definition, _)| definition.id == field_id)
            .map(|(definition, _)| definition)
            .ok_or("custom metadata field is no longer available")?;
        if definition.field_type != story_core::FieldType::LongText {
            return Err("selected custom field is not long text".into());
        }
        let targets = if self.custom_metadata_state.scene_value_targets().is_empty() {
            vec![scene_id]
        } else {
            self.custom_metadata_state.scene_value_targets().to_vec()
        };
        if let Err(error) = self.app.set_custom_field_for_scenes(
            &targets,
            field_id,
            &story_core::FieldValue::Text(text.to_owned()),
        ) {
            self.mode = Some('Y');
            self.prompt = text.to_owned();
            self.prompt_cursor = grapheme_count(&self.prompt);
            self.message = format!("Value was not saved: {error} · correct it and retry");
            return Ok(());
        }
        self.custom_metadata_state.clear_scene_value();
        self.custom_metadata_state.clear_scene_value_targets();
        self.prompt_selection_anchor = None;
        self.refresh()?;
        self.select_scene_in_current_outliner(scene_id);
        self.message = if targets.len() == 1 {
            format!("{} saved", definition.name)
        } else {
            format!(
                "{} saved for {} selected scenes",
                definition.name,
                targets.len()
            )
        };
        Ok(())
    }

    pub(super) fn start_scene_custom_field_rename(
        &mut self,
        scene_id: SceneId,
        definition: story_core::CustomFieldDefinition,
    ) {
        self.custom_metadata_state
            .set_pending(PendingCustomFieldDefinition {
                scene_id,
                owner: Some(story_core::CustomFieldOwner::Scene(scene_id)),
                applicable_owners: None,
                field_id: Some(definition.id),
                field_type: Some(definition.field_type),
                name: Some(definition.name.clone()),
                enum_values: definition.enum_values,
                reference_kind: definition.reference_kind,
                stage: CustomFieldDefinitionStage::Rename,
            });
        self.help_panel = None;
        self.mode = Some('D');
        self.prompt = definition.name;
        self.prompt_cursor = grapheme_count(&self.prompt);
        self.prompt_selection_anchor = None;
        self.message = "Rename custom field · edit text · Enter saves · Esc cancels".into();
    }

    pub(super) fn start_scene_custom_field_choices_edit(
        &mut self,
        scene_id: SceneId,
        definition: story_core::CustomFieldDefinition,
    ) {
        self.custom_metadata_state
            .set_pending(PendingCustomFieldDefinition {
                scene_id,
                owner: Some(story_core::CustomFieldOwner::Scene(scene_id)),
                applicable_owners: None,
                field_id: Some(definition.id),
                field_type: Some(story_core::FieldType::Enum),
                name: Some(definition.name.clone()),
                enum_values: definition.enum_values.clone(),
                reference_kind: None,
                stage: CustomFieldDefinitionStage::EditChoices,
            });
        self.help_panel = None;
        self.mode = Some('D');
        self.prompt = definition.enum_values.join("; ");
        self.prompt_cursor = grapheme_count(&self.prompt);
        self.prompt_selection_anchor = None;
        self.message = format!(
            "Edit choices for {} · separate choices with semicolons · Enter saves · Esc cancels",
            definition.name
        );
    }

    pub(super) fn open_scene_custom_field_type_picker(&mut self, scene_id: SceneId) {
        self.custom_metadata_state
            .set_pending(PendingCustomFieldDefinition {
                scene_id,
                owner: Some(story_core::CustomFieldOwner::Scene(scene_id)),
                applicable_owners: None,
                field_id: None,
                field_type: None,
                name: None,
                enum_values: Vec::new(),
                reference_kind: None,
                stage: CustomFieldDefinitionStage::Name,
            });
        self.help_panel = Some(HelpPanel {
            title: "Choose Custom Metadata Type".into(),
            lines: vec![
                "Text".into(),
                "Long text".into(),
                "Whole number".into(),
                "Decimal number".into(),
                "Yes or no".into(),
                "Date and time".into(),
                "Choice".into(),
                "Single linked record".into(),
                "Multiple linked records".into(),
            ],
            scroll: 0,
        });
        self.message = "Choose a field type · ↑/↓ select · Enter continue · Esc cancel".into();
    }

    pub(super) fn select_scene_custom_field_type(&mut self, selected: usize) {
        const FIELD_TYPES: [story_core::FieldType; 9] = [
            story_core::FieldType::Text,
            story_core::FieldType::LongText,
            story_core::FieldType::Integer,
            story_core::FieldType::Decimal,
            story_core::FieldType::Boolean,
            story_core::FieldType::DateTime,
            story_core::FieldType::Enum,
            story_core::FieldType::EntityRef,
            story_core::FieldType::EntityRefs,
        ];
        let Some(field_type) = FIELD_TYPES.get(selected).copied() else {
            self.custom_metadata_state.clear_pending();
            self.message = "No custom metadata field type selected · unchanged".into();
            return;
        };
        let Some(pending) = self.custom_metadata_state.pending_mut() else {
            self.message = "Custom metadata creation expired · no field added".into();
            return;
        };
        pending.field_type = Some(field_type);
        if let Some(owners) = pending.applicable_owners.as_ref() {
            let lines = [
                story_core::CustomFieldOwnerKind::Book,
                story_core::CustomFieldOwnerKind::Section,
                story_core::CustomFieldOwnerKind::Chapter,
                story_core::CustomFieldOwnerKind::Scene,
                story_core::CustomFieldOwnerKind::Character,
            ]
            .into_iter()
            .map(|kind| {
                format!(
                    "[{}] {}",
                    if owners.contains(&kind) { "x" } else { " " },
                    custom_field_owner_label(kind)
                )
            })
            .collect();
            if let Some(pending) = self.custom_metadata_state.pending_mut() {
                pending.stage = CustomFieldDefinitionStage::Applicability;
            }
            self.help_panel = Some(HelpPanel {
                title: "Custom Metadata Applicability".into(),
                lines,
                scroll: 0,
            });
            self.message = "Space toggles owner types · Enter continues · Esc cancels".into();
            return;
        }
        self.mode = Some('D');
        self.prompt.clear();
        self.message = "Name the new optional custom field · Enter continues · Esc cancels".into();
    }

    pub(super) fn open_scene_custom_field_reference_kind_picker(&mut self) {
        let Some(pending) = self.custom_metadata_state.pending_mut() else {
            self.message = "Custom metadata creation expired · no field added".into();
            return;
        };
        pending.stage = CustomFieldDefinitionStage::ReferenceKind;
        self.help_panel = Some(HelpPanel {
            title: "Choose Custom Metadata Reference Type".into(),
            lines: vec![
                "Character".into(),
                "Location".into(),
                "Plotline".into(),
                "Event".into(),
                "Scene".into(),
            ],
            scroll: 0,
        });
        self.message =
            "Choose the linked record type · ↑/↓ select · Enter create · Esc cancel".into();
    }

    pub(super) fn select_scene_custom_field_reference_kind(
        &mut self,
        selected: usize,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(reference_kind) = ["character", "location", "plotline", "event", "scene"]
            .get(selected)
            .copied()
        else {
            self.custom_metadata_state.clear_pending();
            self.message = "No linked-record type selected · field not added".into();
            return Ok(());
        };
        let Some(pending) = self.custom_metadata_state.pending_mut() else {
            self.message = "Custom metadata creation expired · no field added".into();
            return Ok(());
        };
        pending.reference_kind = Some(reference_kind.into());
        self.finish_scene_custom_field_definition()
    }

    pub(super) fn finish_scene_custom_field_definition(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(pending) = self.custom_metadata_state.pending() else {
            self.mode = None;
            self.message = "Custom metadata creation expired · no field added".into();
            return Ok(());
        };
        let (scene_id, owner, applicable_owners, definition) = (
            pending.scene_id,
            pending
                .owner
                .unwrap_or(story_core::CustomFieldOwner::Scene(pending.scene_id)),
            pending.applicable_owners.clone(),
            story_core::CustomFieldDefinition {
                id: story_core::FieldId::new(),
                name: pending.name.clone().unwrap_or_default(),
                field_type: pending.field_type.unwrap_or(story_core::FieldType::Text),
                required: false,
                default_value: None,
                enum_values: pending.enum_values.clone(),
                reference_kind: pending.reference_kind.clone(),
            },
        );
        let define_result = if let Some(owners) = applicable_owners.as_ref() {
            self.app.define_custom_field_for_owners(&definition, owners)
        } else if matches!(owner, story_core::CustomFieldOwner::Scene(_)) {
            self.app.define_custom_field(&definition)
        } else {
            self.app
                .define_custom_field_for_owners(&definition, &[owner.kind()])
        };
        if let Err(error) = define_result {
            if let Some(pending) = self.custom_metadata_state.pending_mut() {
                pending.stage = CustomFieldDefinitionStage::Name;
            }
            self.mode = Some('D');
            self.prompt = definition.name;
            self.help_panel = None;
            self.message =
                format!("Custom metadata field was not added: {error} · revise its name");
            return Ok(());
        }
        self.custom_metadata_state.clear_pending();
        self.mode = None;
        self.prompt.clear();
        self.help_panel = None;
        self.refresh()?;
        if matches!(owner, story_core::CustomFieldOwner::Scene(_)) {
            self.select_scene_in_current_outliner(scene_id);
        }
        self.message = format!(
            "Added optional {} field ‘{}’",
            custom_field_type_label(definition.field_type),
            definition.name
        );
        Ok(())
    }

    pub(super) fn handle_scene_custom_field_definition_input(
        &mut self,
        input: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(pending) = self.custom_metadata_state.pending() else {
            self.mode = None;
            self.message = "Custom metadata creation expired · no field added".into();
            return Ok(());
        };
        match pending.stage {
            CustomFieldDefinitionStage::Applicability => {
                self.mode = None;
                self.message = "Choose the field's applicable manuscript types first".into();
            }
            CustomFieldDefinitionStage::Name => {
                let name = input.trim();
                if name.is_empty() {
                    self.mode = Some('D');
                    self.message = "Field name cannot be empty · enter a name or press Esc".into();
                    return Ok(());
                }
                let field_type = pending.field_type.unwrap_or(story_core::FieldType::Text);
                if let Some(pending) = self.custom_metadata_state.pending_mut() {
                    pending.name = Some(name.to_owned());
                }
                match field_type {
                    story_core::FieldType::Enum => {
                        if let Some(pending) = self.custom_metadata_state.pending_mut() {
                            pending.stage = CustomFieldDefinitionStage::EnumValues;
                        }
                        self.mode = Some('D');
                        self.message =
                            "Enter the choice values separated by semicolons · Enter continues"
                                .into();
                    }
                    story_core::FieldType::EntityRef | story_core::FieldType::EntityRefs => {
                        self.mode = None;
                        self.open_scene_custom_field_reference_kind_picker();
                    }
                    _ => self.finish_scene_custom_field_definition()?,
                }
            }
            CustomFieldDefinitionStage::EnumValues => {
                let values = input
                    .split(';')
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .map(str::to_owned)
                    .collect::<Vec<_>>();
                if values.is_empty() {
                    self.mode = Some('D');
                    self.message =
                        "A choice field needs at least one value separated by semicolons".into();
                    return Ok(());
                }
                if let Some(pending) = self.custom_metadata_state.pending_mut() {
                    pending.enum_values = values;
                }
                self.finish_scene_custom_field_definition()?;
            }
            CustomFieldDefinitionStage::EditChoices => {
                let values = input
                    .split(';')
                    .map(str::trim)
                    .map(str::to_owned)
                    .collect::<Vec<_>>();
                let (scene_id, owner, field_id, field_name) = {
                    let pending = self
                        .custom_metadata_state
                        .pending()
                        .ok_or("custom choice editor expired")?;
                    (
                        pending.scene_id,
                        pending.owner,
                        pending.field_id.ok_or("custom field identity is missing")?,
                        pending.name.as_deref().unwrap_or("custom field").to_owned(),
                    )
                };
                if let Err(error) = self.app.update_custom_field_enum_values(field_id, &values) {
                    self.mode = Some('D');
                    self.prompt = input.to_owned();
                    self.prompt_cursor = grapheme_count(&self.prompt);
                    self.prompt_selection_anchor = None;
                    self.message = format!("Choice values were not updated: {error}");
                    return Ok(());
                }
                self.custom_metadata_state.clear_pending();
                self.mode = None;
                self.prompt.clear();
                self.refresh()?;
                if matches!(owner, Some(story_core::CustomFieldOwner::Scene(_)) | None) {
                    self.select_scene_in_current_outliner(scene_id);
                }
                self.message = format!("Updated choices for {field_name}");
            }
            CustomFieldDefinitionStage::EditDefault => {
                let (scene_id, field_id) = {
                    let pending = self
                        .custom_metadata_state
                        .pending()
                        .ok_or("custom default editor expired")?;
                    (
                        pending.scene_id,
                        pending.field_id.ok_or("custom field identity is missing")?,
                    )
                };
                let definition = self
                    .app
                    .list_custom_field_definitions()?
                    .into_iter()
                    .find(|definition| definition.id == field_id)
                    .ok_or("custom metadata field is no longer available")?;
                let value = match custom_field_value_from_input(self, &definition, input) {
                    Ok(value) => value,
                    Err(error) => {
                        self.mode = Some('D');
                        self.prompt = input.to_owned();
                        self.prompt_cursor = grapheme_count(&self.prompt);
                        self.prompt_selection_anchor = None;
                        self.message = format!("Default was not updated: {error}");
                        return Ok(());
                    }
                };
                if let Err(error) = self.app.update_custom_field_default(field_id, Some(&value)) {
                    self.mode = Some('D');
                    self.prompt = input.to_owned();
                    self.prompt_cursor = grapheme_count(&self.prompt);
                    self.prompt_selection_anchor = None;
                    self.message = format!("Default was not updated: {error}");
                    return Ok(());
                }
                self.custom_metadata_state.clear_pending();
                self.mode = None;
                self.prompt.clear();
                self.refresh()?;
                self.select_scene_in_current_outliner(scene_id);
                self.message = format!(
                    "Updated default for {}; existing scene values were left unchanged",
                    definition.name
                );
            }
            CustomFieldDefinitionStage::ReferenceKind => {
                self.mode = None;
                self.message = "Choose a linked-record type or press Esc to cancel".into();
            }
            CustomFieldDefinitionStage::Rename => {
                let name = input.trim();
                if name.is_empty() {
                    self.mode = Some('D');
                    self.message = "Field name cannot be empty · enter a name or press Esc".into();
                    return Ok(());
                }
                let (scene_id, field_id, structural_owner) = {
                    let pending = self
                        .custom_metadata_state
                        .pending()
                        .ok_or("custom field rename expired")?;
                    (
                        pending.scene_id,
                        pending.field_id.ok_or("custom field identity is missing")?,
                        pending.owner,
                    )
                };
                if let Err(error) = self.app.rename_custom_field(field_id, name) {
                    self.mode = Some('D');
                    self.prompt = name.to_owned();
                    self.prompt_cursor = grapheme_count(&self.prompt);
                    self.prompt_selection_anchor = None;
                    self.message = format!("Custom field was not renamed: {error}");
                    return Ok(());
                }
                self.custom_metadata_state.clear_pending();
                self.custom_metadata_state.set_owner_management(None);
                self.mode = None;
                self.prompt.clear();
                self.refresh()?;
                if structural_owner.is_none() {
                    self.select_scene_in_current_outliner(scene_id);
                }
                self.message = format!("Renamed custom field to ‘{name}’");
            }
        }
        Ok(())
    }
    pub(super) fn open_scene_custom_metadata_picker(&mut self) {
        let Some(scene_id) = selected_scene_for_workspace(self) else {
            self.message = "Select a scene in the Outline before editing custom metadata".into();
            return;
        };
        let fields = match self.app.scene_custom_field_values(scene_id) {
            Ok(fields) => fields,
            Err(error) => {
                self.message = format!("Custom metadata could not be loaded: {error}");
                return;
            }
        };
        let mut lines = fields
            .iter()
            .map(|(definition, _)| format!("{} · Edit value or field settings…", definition.name))
            .collect::<Vec<_>>();
        lines.push("Add Custom Field…".into());
        lines.push("Restore Deleted Custom Field…".into());
        if fields.is_empty() {
            lines.insert(0, "No custom fields are defined for this scene.".into());
        }
        self.help_panel = Some(HelpPanel {
            title: "Scene Custom Metadata".into(),
            lines,
            scroll: 0,
        });
        self.message = "Custom fields only · Enter edits · Esc closes".into();
    }

    pub(super) fn selected_custom_metadata_owner(&self) -> Option<story_core::CustomFieldOwner> {
        let pane = self.focused_registered_pane();
        if let Some(pane) = pane.filter(|pane| {
            pane.workspace == Workspace::Characters
                && pane.source_key.eq_ignore_ascii_case("workspace:characters")
        }) {
            return character_workspace_selected_id(self, pane, pane.selected)
                .map(story_core::CustomFieldOwner::Character);
        }
        let pane = pane.filter(|pane| pane.workspace == Workspace::Outline);
        let row = if let Some(pane) = pane {
            outline_rows_for_pane(self, pane)
                .get(pane.selected)
                .cloned()
        } else {
            outline_rows(self).get(self.selected).cloned()
        }?;
        match row {
            OutlineRow::Book(id) => Some(story_core::CustomFieldOwner::Book(id)),
            OutlineRow::Section { id, .. } => Some(story_core::CustomFieldOwner::Section(id)),
            OutlineRow::Chapter { id, .. } => Some(story_core::CustomFieldOwner::Chapter(id)),
            OutlineRow::Scene(id) => Some(story_core::CustomFieldOwner::Scene(id)),
            OutlineRow::ContentUnit(_) => None,
        }
    }

    pub(super) fn open_outline_item_custom_metadata_picker(&mut self) {
        let Some(owner) = self.selected_custom_metadata_owner() else {
            self.message = "Select an item with custom metadata to edit its fields".into();
            return;
        };
        let fields = match self.app.custom_field_values_for_owner(owner) {
            Ok(fields) => fields,
            Err(error) => {
                self.message = format!("Custom metadata could not be loaded: {error}");
                return;
            }
        };
        let mut lines = fields
            .iter()
            .map(|(definition, value)| {
                format!(
                    "{}: {}",
                    definition.name,
                    custom_field_display_value(self, definition, value.clone())
                )
            })
            .collect::<Vec<_>>();
        lines.push("Add Custom Field…".into());
        lines.push("Manage Custom Field Definitions…".into());
        lines.push("Restore Deleted Custom Field…".into());
        if fields.is_empty() {
            lines.insert(0, "No custom fields apply to this item yet.".into());
        }
        self.custom_metadata_state.set_owner_value(None);
        self.custom_metadata_state.set_owner_management(None);
        self.help_panel = Some(HelpPanel {
            title: "Custom Metadata".into(),
            lines,
            scroll: 0,
        });
        self.message = "Custom metadata · Enter edits or adds · Esc closes".into();
    }

    pub(super) fn open_owner_custom_field_type_picker(
        &mut self,
        owner: story_core::CustomFieldOwner,
    ) {
        self.custom_metadata_state
            .set_pending(PendingCustomFieldDefinition {
                scene_id: SceneId::new(),
                owner: Some(owner),
                applicable_owners: Some(vec![owner.kind()]),
                field_id: None,
                field_type: None,
                name: None,
                enum_values: Vec::new(),
                reference_kind: None,
                stage: CustomFieldDefinitionStage::Name,
            });
        self.help_panel = Some(HelpPanel {
            title: "Choose Custom Metadata Type".into(),
            lines: vec![
                "Text".into(),
                "Long text".into(),
                "Whole number".into(),
                "Decimal number".into(),
                "Yes or no".into(),
                "Date and time".into(),
                "Choice".into(),
                "Single linked record".into(),
                "Multiple linked records".into(),
            ],
            scroll: 0,
        });
        self.message = "Choose a field type · Enter continues · Esc cancels".into();
    }
}

pub(super) fn custom_field_display_value(
    state: &AppState,
    definition: &story_core::CustomFieldDefinition,
    value: Option<story_core::FieldValue>,
) -> String {
    use story_core::FieldValue;

    let Some(value) = value else {
        return "(not set)".into();
    };
    match value {
        FieldValue::Text(value) => {
            if value.is_empty() {
                "(empty)".into()
            } else {
                value
            }
        }
        FieldValue::Integer(value) => value.to_string(),
        FieldValue::Decimal(value) | FieldValue::DateTime(value) | FieldValue::Enum(value) => value,
        FieldValue::Boolean(value) => if value { "Yes" } else { "No" }.into(),
        FieldValue::EntityRef(id) => custom_entity_display_name(
            state,
            definition.reference_kind.as_deref().unwrap_or_default(),
            &id,
        ),
        FieldValue::EntityRefs(ids) => {
            let kind = definition.reference_kind.as_deref().unwrap_or_default();
            ids.iter()
                .map(|id| custom_entity_display_name(state, kind, id))
                .collect::<Vec<_>>()
                .join(", ")
        }
    }
    .to_owned()
}

pub(super) fn custom_field_type_label(field_type: story_core::FieldType) -> &'static str {
    match field_type {
        story_core::FieldType::Text => "text",
        story_core::FieldType::LongText => "long text",
        story_core::FieldType::Integer => "whole number",
        story_core::FieldType::Decimal => "decimal",
        story_core::FieldType::Boolean => "yes/no",
        story_core::FieldType::DateTime => "date/time",
        story_core::FieldType::Enum => "choice",
        story_core::FieldType::EntityRef => "single linked-record",
        story_core::FieldType::EntityRefs => "multiple linked-record",
    }
}

pub(super) fn custom_field_owner_label(owner: story_core::CustomFieldOwnerKind) -> &'static str {
    match owner {
        story_core::CustomFieldOwnerKind::Book => "Book",
        story_core::CustomFieldOwnerKind::Section => "Section",
        story_core::CustomFieldOwnerKind::Chapter => "Chapter",
        story_core::CustomFieldOwnerKind::Scene => "Scene",
        story_core::CustomFieldOwnerKind::Character => "Character",
    }
}

pub(super) fn custom_field_prompt_value(
    state: &AppState,
    definition: &story_core::CustomFieldDefinition,
    value: Option<story_core::FieldValue>,
) -> String {
    use story_core::FieldValue;

    match value {
        None => String::new(),
        Some(FieldValue::Text(value)) => value,
        Some(FieldValue::Integer(value)) => value.to_string(),
        Some(
            FieldValue::Decimal(value) | FieldValue::DateTime(value) | FieldValue::Enum(value),
        ) => value,
        Some(FieldValue::Boolean(value)) => value.to_string(),
        Some(FieldValue::EntityRef(id)) => custom_entity_display_name(
            state,
            definition.reference_kind.as_deref().unwrap_or_default(),
            &id,
        ),
        Some(FieldValue::EntityRefs(ids)) => {
            let kind = definition.reference_kind.as_deref().unwrap_or_default();
            ids.iter()
                .map(|id| custom_entity_display_name(state, kind, id))
                .collect::<Vec<_>>()
                .join("; ")
        }
    }
}

pub(super) fn custom_field_value_from_input(
    state: &AppState,
    definition: &story_core::CustomFieldDefinition,
    input: &str,
) -> Result<story_core::FieldValue, Box<dyn std::error::Error>> {
    use story_core::{FieldType, FieldValue};

    let value = match definition.field_type {
        FieldType::Text | FieldType::LongText => FieldValue::Text(input.to_owned()),
        FieldType::Integer => FieldValue::Integer(
            input
                .parse()
                .map_err(|_| format!("{} must be a whole number", definition.name))?,
        ),
        FieldType::Decimal => FieldValue::Decimal(input.to_owned()),
        FieldType::Boolean => {
            let value = match input.trim().to_ascii_lowercase().as_str() {
                "true" | "yes" | "y" => true,
                "false" | "no" | "n" => false,
                _ => return Err(format!("{} must be yes or no", definition.name).into()),
            };
            FieldValue::Boolean(value)
        }
        FieldType::DateTime => FieldValue::DateTime(input.to_owned()),
        FieldType::Enum => FieldValue::Enum(input.to_owned()),
        FieldType::EntityRef => FieldValue::EntityRef(resolve_custom_metadata_entity_id(
            state,
            definition.reference_kind.as_deref().unwrap_or_default(),
            input.trim(),
        )?),
        FieldType::EntityRefs => {
            let names = input
                .split(';')
                .map(str::trim)
                .filter(|name| !name.is_empty());
            let mut ids = Vec::new();
            for name in names {
                let id = resolve_custom_metadata_entity_id(
                    state,
                    definition.reference_kind.as_deref().unwrap_or_default(),
                    name,
                )?;
                if ids.contains(&id) {
                    return Err(
                        format!("{} contains a duplicate linked record", definition.name).into(),
                    );
                }
                ids.push(id);
            }
            FieldValue::EntityRefs(ids)
        }
    };
    if definition.required
        && (matches!(&value, FieldValue::Text(text) if text.is_empty())
            || matches!(&value, FieldValue::EntityRefs(ids) if ids.is_empty()))
    {
        return Err(format!("{} is required", definition.name).into());
    }
    definition
        .validate(&value)
        .map_err(|error| error.to_string())?;
    Ok(value)
}

pub(super) fn parse_custom_numeric_query_operand(
    input: &str,
) -> Result<(story_core::MetadataComparison, &str), Box<dyn std::error::Error>> {
    use story_core::MetadataComparison as Comparison;

    for (prefix, comparison) in [
        (">=", Comparison::GreaterThanOrEqual),
        ("<=", Comparison::LessThanOrEqual),
        ("!=", Comparison::NotEqual),
        (">", Comparison::GreaterThan),
        ("<", Comparison::LessThan),
        ("=", Comparison::Equal),
    ] {
        if let Some(operand) = input.strip_prefix(prefix) {
            let operand = operand.trim();
            if operand.is_empty() {
                return Err("enter a number after the comparison operator".into());
            }
            return Ok((comparison, operand));
        }
    }
    if input.trim().is_empty() {
        return Err("enter a numeric value".into());
    }
    Ok((Comparison::Equal, input.trim()))
}

pub(super) fn resolve_custom_metadata_entity_id(
    state: &AppState,
    kind: &str,
    name: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    let candidates = match kind {
        "character" => state
            .app
            .list_characters()?
            .into_iter()
            .map(|record| (record.name, record.id.to_string()))
            .collect::<Vec<_>>(),
        "location" => state
            .app
            .list_locations()?
            .into_iter()
            .map(|record| (record.name, record.id.to_string()))
            .collect::<Vec<_>>(),
        "plotline" => state
            .app
            .list_plotlines()?
            .into_iter()
            .map(|record| (record.name, record.id.to_string()))
            .collect::<Vec<_>>(),
        "event" => state
            .app
            .list_events()?
            .into_iter()
            .map(|record| (record.title, record.id.to_string()))
            .collect::<Vec<_>>(),
        "scene" => state
            .app
            .list_scenes(false)?
            .into_iter()
            .map(|record| (record.scene.title, record.scene.id.to_string()))
            .collect::<Vec<_>>(),
        _ => return Err(format!("unsupported linked-record type: {kind}").into()),
    };
    let mut matches = candidates
        .into_iter()
        .filter(|(candidate, _)| candidate == name)
        .map(|(_, id)| id);
    let Some(id) = matches.next() else {
        return Err(format!("no {kind} named ‘{name}’ exists").into());
    };
    if matches.next().is_some() {
        return Err(format!("more than one {kind} is named ‘{name}’").into());
    }
    Ok(id)
}

pub(super) fn custom_entity_display_name(state: &AppState, kind: &str, id: &str) -> String {
    match kind {
        "character" => state
            .app
            .list_characters()
            .ok()
            .and_then(|items| items.into_iter().find(|item| item.id.to_string() == id))
            .map(|item| item.name),
        "location" => state
            .app
            .list_locations()
            .ok()
            .and_then(|items| items.into_iter().find(|item| item.id.to_string() == id))
            .map(|item| item.name),
        "plotline" => state
            .app
            .list_plotlines()
            .ok()
            .and_then(|items| items.into_iter().find(|item| item.id.to_string() == id))
            .map(|item| item.name),
        "event" => state
            .app
            .list_events()
            .ok()
            .and_then(|items| items.into_iter().find(|item| item.id.to_string() == id))
            .map(|item| item.title),
        "scene" => id
            .parse::<uuid::Uuid>()
            .ok()
            .and_then(|uuid| state.app.get_scene(SceneId(uuid)).ok())
            .map(|record| record.scene.title),
        _ => None,
    }
    .unwrap_or_else(|| "Linked record unavailable".into())
}
