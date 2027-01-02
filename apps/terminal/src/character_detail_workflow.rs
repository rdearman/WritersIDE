//! Character dossier text and structured-choice editing workflows.

use crate::character_workspace_projection::empty_character_relationship;
use crate::{
    AppState, CharacterChoiceField, CharacterChoicePicker, HelpPanel, PendingSceneCharacterEdit,
    Workspace, character_relationship_pair_at, character_workspace_row_for_id,
    character_workspace_selected_id, grapheme_count, parse_participation_role,
    participation_role_label, selected_scene_for_workspace,
};
use std::collections::BTreeMap;

impl AppState {
    pub(super) fn edit_focused_character_detail_field(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let pane = self
            .focused_registered_pane()
            .ok_or("the focused Characters pane is unavailable")?;
        let field = pane.outline_detail_field;
        let matrix = pane.source_key == "workspace:character-matrix";
        if matrix {
            let Some((source, target)) = character_relationship_pair_at(&self.app, self.selected)?
            else {
                self.message = "Select a relationship cell first".into();
                return Ok(());
            };
            if source == target {
                self.message = "The matrix diagonal is not applicable".into();
                return Ok(());
            }
            let relation = self
                .app
                .character_relationships(source)?
                .into_iter()
                .find(|item| item.target_character_id == target)
                .unwrap_or_else(|| empty_character_relationship(source, target));
            let (label, value) = match field {
                0 => ("Public relationship", relation.public_relationship),
                1 => ("Private attitude", relation.private_attitude),
                2 => ("Hidden agenda", relation.hidden_agenda),
                3 => ("Leverage", relation.leverage),
                4 => (
                    "Trust (0–5, blank clears)",
                    relation
                        .trust
                        .map_or_else(String::new, |value| value.to_string()),
                ),
                5 => ("Notes", relation.notes),
                _ => {
                    self.message = "Select a relationship field".into();
                    return Ok(());
                }
            };
            self.mode = Some('Y');
            self.prompt = value;
            self.prompt_cursor = grapheme_count(&self.prompt);
            self.prompt_selection_anchor = None;
            self.message = format!("{label} · edit text · Enter saves · Esc cancels");
            return Ok(());
        }
        let character = character_workspace_selected_id(self, pane, self.selected)
            .ok_or("select a character first")?;
        if field == 3 {
            self.open_character_choice_picker(character, CharacterChoiceField::Role)?;
            return Ok(());
        }
        if field == 11 {
            self.open_character_choice_picker(character, CharacterChoiceField::PrimaryPlotline)?;
            return Ok(());
        }
        if field == 2 {
            self.open_character_choice_picker(character, CharacterChoiceField::Gender)?;
            return Ok(());
        }
        if field == 4 {
            self.open_outline_item_custom_metadata_picker();
            self.message = "Character Custom Metadata · use fields for age, pronouns, pronunciation, initials, occupation or personality · Enter edits or adds".into();
            return Ok(());
        }
        let record = self.app.get_character(character)?;
        let (label, value) = match field {
            0 => ("Full name", record.full_name),
            1 => ("Preferred name", record.preferred_name),
            5 => (
                "Aliases / nicknames · one per line",
                record.aliases.join("\n"),
            ),
            6 => ("Public mask", record.public_mask),
            7 => ("Goals", record.goals),
            8 => ("Motivations", record.motivations),
            9 => ("Vulnerability / leverage", record.vulnerability),
            10 => ("Moral boundary", record.moral_boundary),
            12 => ("Physical description", record.description),
            13 => ("Background", record.background),
            14 => ("Secrets", record.secrets),
            15 => ("Internal conflict", record.internal_conflict),
            16 => ("External conflict", record.external_conflict),
            17 => ("Notes", record.notes),
            _ => {
                self.message = "Select a character profile field".into();
                return Ok(());
            }
        };
        self.mode = Some('Y');
        self.prompt = value;
        self.prompt_cursor = grapheme_count(&self.prompt);
        self.prompt_selection_anchor = None;
        self.message = format!("{label} · Enter adds paragraph · Ctrl+S saves · Esc cancels");
        Ok(())
    }

    pub(super) fn save_focused_character_detail_text(
        &mut self,
        value: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let pane = self
            .focused_registered_pane()
            .ok_or("the focused Characters pane is unavailable")?;
        let field = pane.outline_detail_field;
        let matrix = pane.source_key == "workspace:character-matrix";
        let character_to_restore = if matrix {
            None
        } else {
            Some(
                character_workspace_selected_id(self, pane, self.selected)
                    .ok_or("select a character first")?,
            )
        };
        if matrix {
            let (source, target) = character_relationship_pair_at(&self.app, self.selected)?
                .ok_or("select a relationship cell first")?;
            if source == target {
                self.message = "The matrix diagonal is not applicable".into();
                return Ok(());
            }
            let mut relationship = self
                .app
                .character_relationships(source)?
                .into_iter()
                .find(|item| item.target_character_id == target)
                .unwrap_or_else(|| empty_character_relationship(source, target));
            match field {
                0 => relationship.public_relationship = value.to_owned(),
                1 => relationship.private_attitude = value.to_owned(),
                2 => relationship.hidden_agenda = value.to_owned(),
                3 => relationship.leverage = value.to_owned(),
                4 => {
                    relationship.trust = if value.trim().is_empty() {
                        None
                    } else {
                        match value.trim().parse::<i32>() {
                            Ok(trust) if (0..=5).contains(&trust) => Some(trust),
                            _ => {
                                self.mode = Some('Y');
                                self.prompt = value.to_owned();
                                self.prompt_cursor = grapheme_count(&self.prompt);
                                self.message = "Trust must be 0–5 or blank · no change made".into();
                                return Ok(());
                            }
                        }
                    };
                }
                5 => relationship.notes = value.to_owned(),
                _ => return Ok(()),
            }
            self.app.set_character_relationship(&relationship)?;
        } else {
            let character = character_to_restore.expect("profile path has a selected character");
            if field == 5 {
                let aliases = value.lines().map(str::to_owned).collect::<Vec<_>>();
                self.app.set_character_aliases(character, &aliases)?;
            } else {
                let field = match field {
                    0 => "full_name",
                    1 => "preferred_name",
                    6 => "public_mask",
                    7 => "goals",
                    8 => "motivations",
                    9 => "vulnerability",
                    10 => "moral_boundary",
                    12 => "description",
                    13 => "background",
                    14 => "secrets",
                    15 => "internal_conflict",
                    16 => "external_conflict",
                    17 => "notes",
                    _ => return Ok(()),
                };
                self.app.set_character_field(character, field, value)?;
            }
        }
        self.refresh()?;
        if let Some(character) = character_to_restore {
            self.restore_character_selection(character);
        }
        if let Some(pane) = self.focused_registered_pane_mut() {
            pane.outline_detail_focused = true;
            pane.outline_detail_field = field;
        }
        self.message = "Character details saved".into();
        Ok(())
    }

    pub(super) fn open_character_choice_picker(
        &mut self,
        character: story_core::CharacterId,
        field: CharacterChoiceField,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let choices = match field {
            CharacterChoiceField::Role => vec![
                ("Major".into(), Some("major".into())),
                ("Supporting".into(), Some("supporting".into())),
                ("Walk-on".into(), Some("walk_on".into())),
            ],
            CharacterChoiceField::PrimaryPlotline => std::iter::once(("None".into(), None))
                .chain(
                    self.app
                        .list_plotlines()?
                        .into_iter()
                        .map(|plotline| (plotline.name, Some(plotline.id.to_string()))),
                )
                .collect(),
            CharacterChoiceField::Gender => {
                self.app.ensure_standard_character_gender_field()?;
                vec![
                    ("Male".into(), Some("Male".into())),
                    ("Female".into(), Some("Female".into())),
                    ("Other".into(), Some("Other".into())),
                    ("Clear value".into(), None),
                ]
            }
        };
        let selected = match field {
            CharacterChoiceField::Role => {
                let role = self.app.get_character(character)?.role;
                choices
                    .iter()
                    .position(|(_, value)| value.as_deref() == Some(role.as_str()))
                    .unwrap_or(0)
            }
            CharacterChoiceField::PrimaryPlotline => {
                let current = self.app.get_character(character)?.primary_plotline_id;
                current
                    .and_then(|id| {
                        let id = id.to_string();
                        choices
                            .iter()
                            .position(|(_, value)| value.as_deref() == Some(id.as_str()))
                    })
                    .unwrap_or(0)
            }
            CharacterChoiceField::Gender => self
                .app
                .custom_field_values_for_owner(story_core::CustomFieldOwner::Character(character))?
                .into_iter()
                .find(|(definition, _)| definition.name.eq_ignore_ascii_case("Gender"))
                .and_then(|(_, value)| match value {
                    Some(story_core::FieldValue::Enum(value)) => {
                        let canonical = match value.to_ascii_lowercase().as_str() {
                            "male" | "man" => "Male",
                            "female" | "woman" => "Female",
                            "other" => "Other",
                            // Older projects may have the former default or
                            // a custom value. Preserve it until the author
                            // explicitly chooses a standard value.
                            _ => return Some(choices.len().saturating_sub(1)),
                        };
                        choices
                            .iter()
                            .position(|(_, choice)| choice.as_deref() == Some(canonical))
                    }
                    _ => Some(choices.len().saturating_sub(1)),
                })
                .unwrap_or(choices.len().saturating_sub(1)),
        };
        self.selection_picker_state
            .set_character_choice(CharacterChoicePicker {
                character,
                choices,
                selected,
                field,
            });
        self.message = match field {
            CharacterChoiceField::Role => {
                "Character role · ↑/↓ choose · Enter applies · Esc cancels".into()
            }
            CharacterChoiceField::PrimaryPlotline => {
                "Primary plotline · ↑/↓ choose · Enter applies · Esc cancels".into()
            }
            CharacterChoiceField::Gender => {
                "Gender · choose a configured category or Clear value · Enter applies · Esc cancels"
                    .into()
            }
        };
        Ok(())
    }

    pub(super) fn finish_character_choice_picker(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(picker) = self.selection_picker_state.take_character_choice() else {
            return Ok(());
        };
        let Some((label, value)) = picker.choices.get(picker.selected).cloned() else {
            self.message = "No character choice selected".into();
            return Ok(());
        };
        match picker.field {
            CharacterChoiceField::Role => self.app.set_character_field(
                picker.character,
                "role",
                value.as_deref().unwrap_or("none"),
            )?,
            CharacterChoiceField::PrimaryPlotline => self.app.set_character_field(
                picker.character,
                "primary_plotline_id",
                value.as_deref().unwrap_or("none"),
            )?,
            CharacterChoiceField::Gender => {
                let definition = self
                    .app
                    .custom_field_definitions_for_owner(
                        story_core::CustomFieldOwnerKind::Character,
                    )?
                    .into_iter()
                    .find(|definition| definition.name.eq_ignore_ascii_case("Gender"))
                    .ok_or("the standard Character Gender field is unavailable")?;
                if let Some(value) = value {
                    self.app.set_custom_field_for_owner(
                        story_core::CustomFieldOwner::Character(picker.character),
                        definition.id,
                        &story_core::FieldValue::Enum(value),
                    )?;
                } else {
                    self.app.clear_custom_field_for_owner(
                        story_core::CustomFieldOwner::Character(picker.character),
                        definition.id,
                    )?;
                }
            }
        }
        self.refresh()?;
        self.restore_character_selection(picker.character);
        if let Some(pane) = self.focused_registered_pane_mut() {
            pane.outline_detail_focused = true;
            pane.outline_detail_field = match picker.field {
                CharacterChoiceField::Role => 3,
                CharacterChoiceField::PrimaryPlotline => 11,
                CharacterChoiceField::Gender => 2,
            };
        }
        self.message = format!(
            "Character {} set to {label}",
            match picker.field {
                CharacterChoiceField::Role => "role",
                CharacterChoiceField::PrimaryPlotline => "primary plotline",
                CharacterChoiceField::Gender => "gender",
            }
        );
        Ok(())
    }
    pub(super) fn restore_character_selection(&mut self, character: story_core::CharacterId) {
        let Some(index) = self
            .focused_registered_pane()
            .filter(|pane| pane.workspace == Workspace::Characters)
            .and_then(|pane| character_workspace_row_for_id(self, pane, character))
        else {
            return;
        };
        if let Some(pane) = self.focused_registered_pane_mut() {
            pane.selected = index;
        }
        self.selected = index;
    }

    pub(super) fn open_scene_character_picker(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let scenes = if self.selected_scenes.is_empty() {
            selected_scene_for_workspace(self)
                .into_iter()
                .collect::<Vec<_>>()
        } else {
            self.selected_scenes.iter().copied().collect::<Vec<_>>()
        };
        if scenes.is_empty() {
            self.message = "Select a scene in the Outline before editing its metadata".into();
            return Ok(());
        }
        let mut existing_by_scene = Vec::with_capacity(scenes.len());
        for scene in &scenes {
            let existing = self
                .app
                .scene_character_analytics(*scene)?
                .into_iter()
                .map(|(id, _, role)| {
                    Ok((
                        story_core::CharacterId(uuid::Uuid::parse_str(&id)?),
                        parse_participation_role(&role)?,
                    ))
                })
                .collect::<Result<BTreeMap<_, _>, Box<dyn std::error::Error>>>()?;
            existing_by_scene.push(existing);
        }
        let choices = self
            .app
            .list_characters()?
            .into_iter()
            .map(|character| (character.id, character.name))
            .collect::<Vec<_>>();
        let mut mixed = vec![false; choices.len()];
        let roles = choices
            .iter()
            .enumerate()
            .map(|(index, (id, _))| {
                let values = existing_by_scene
                    .iter()
                    .map(|existing| existing.get(id).copied())
                    .collect::<Vec<_>>();
                let first = values.first().copied().flatten();
                if values.iter().any(|value| *value != values[0]) {
                    mixed[index] = true;
                    None
                } else {
                    first
                }
            })
            .collect::<Vec<_>>();
        self.scene_association_state
            .set_character_edit(Some(PendingSceneCharacterEdit {
                scenes: scenes.clone(),
                choices,
                original_roles: roles.clone(),
                original_mixed: mixed.clone(),
                roles,
                mixed,
                selected: 0,
                inline_created: false,
            }));
        self.restore_pending_scene_character_editor();
        Ok(())
    }

    pub(super) fn restore_pending_scene_character_editor(&mut self) {
        let Some(edit) = self.scene_association_state.character_edit() else {
            return;
        };
        let lines = if edit.choices.is_empty() {
            vec!["No characters are defined in this project.".into()]
        } else {
            edit.choices
                .iter()
                .zip(&edit.roles)
                .zip(&edit.mixed)
                .map(|(((_, name), role), mixed)| {
                    format!(
                        "[{}] {name}",
                        if *mixed {
                            "~".to_owned()
                        } else {
                            participation_role_label(*role).to_owned()
                        }
                    )
                })
                .collect()
        };
        let mut lines = lines;
        lines.push("Create new character…".into());
        let selected_scenes = edit.scenes.len();
        let has_characters = !edit.choices.is_empty();
        let selected = edit.selected.min(lines.len().saturating_sub(1));
        self.help_panel = Some(HelpPanel {
            title: "Edit Scene Characters".into(),
            lines,
            scroll: selected,
        });
        self.message = if has_characters {
            if selected_scenes > 1 {
                format!(
                    "{} selected scenes · ~ means mixed roles · saving applies the listed roles to all · Space toggles · R cycles · Enter saves · Esc cancels",
                    selected_scenes
                )
            } else {
                "Space adds or removes · R cycles role · Enter saves · Esc cancels".into()
            }
        } else {
            "No characters to assign · Esc returns to metadata".into()
        };
    }

    pub(super) fn cycle_pending_scene_character_role(&mut self, selected: usize) {
        let Some(edit) = self.scene_association_state.character_edit_mut() else {
            self.message = "Character editor expired · participation unchanged".into();
            return;
        };
        let Some(role) = edit.roles.get_mut(selected) else {
            self.message = "No character is selected".into();
            return;
        };
        *role = Some(match *role {
            None => story_core::ParticipationRole::Major,
            Some(story_core::ParticipationRole::Pov) => story_core::ParticipationRole::Major,
            Some(story_core::ParticipationRole::Major) => story_core::ParticipationRole::Minor,
            Some(story_core::ParticipationRole::Minor) => story_core::ParticipationRole::OffCamera,
            Some(story_core::ParticipationRole::OffCamera) => {
                story_core::ParticipationRole::Mentioned
            }
            Some(story_core::ParticipationRole::Mentioned) => story_core::ParticipationRole::Pov,
        });
        if let Some(mixed) = edit.mixed.get_mut(selected) {
            *mixed = false;
        }
        if let Some(panel) = self.help_panel.as_mut()
            && let Some((_, name)) = edit.choices.get(selected)
            && let Some(line) = panel.lines.get_mut(selected)
        {
            *line = format!("[{}] {name}", participation_role_label(*role));
        }
    }

    pub(super) fn toggle_pending_scene_character(&mut self, selected: usize) {
        let Some(edit) = self.scene_association_state.character_edit_mut() else {
            self.message = "Character editor expired · participation unchanged".into();
            return;
        };
        let (Some((_, name)), Some(role)) =
            (edit.choices.get(selected), edit.roles.get_mut(selected))
        else {
            self.message = "No character is selected".into();
            return;
        };
        *role = if role.is_some() {
            None
        } else {
            Some(story_core::ParticipationRole::Major)
        };
        if let Some(mixed) = edit.mixed.get_mut(selected) {
            *mixed = false;
        }
        if let Some(panel) = self.help_panel.as_mut()
            && let Some(line) = panel.lines.get_mut(selected)
        {
            *line = format!("[{}] {name}", participation_role_label(*role));
        }
    }

    pub(super) fn save_pending_scene_characters(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(edit) = self.scene_association_state.character_edit() else {
            self.message = "Character editor expired · participation unchanged".into();
            return Ok(());
        };
        let participants = edit
            .choices
            .iter()
            .zip(&edit.roles)
            .filter_map(|((id, _), role)| role.map(|role| (*id, role)))
            .collect::<Vec<_>>();
        let scenes = edit.scenes.clone();
        if let Err(error) = self
            .app
            .set_scene_characters_for_scenes(&scenes, &participants)
        {
            self.message = format!("Character participation was not saved: {error}");
            return Ok(());
        }
        self.scene_association_state.set_character_edit(None);
        self.help_panel = None;
        self.refresh()?;
        if let Some(scene_id) = scenes.first().copied() {
            self.select_scene_in_current_outliner(scene_id);
        }
        self.message = format!(
            "Saved character participation for {} scene{} ({} association{})",
            scenes.len(),
            if scenes.len() == 1 { "" } else { "s" },
            participants.len(),
            if participants.len() == 1 { "" } else { "s" },
        );
        Ok(())
    }
}
