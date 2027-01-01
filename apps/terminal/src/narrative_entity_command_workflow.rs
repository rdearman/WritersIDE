//! Legacy command compatibility for narrative entities and their links.
//!
//! Character, location, plotline, scene-association and issue actions continue
//! to invoke the same application services and workspace transitions.

use super::*;

pub(super) fn handle(state: &mut AppState, cmd: &str) -> Result<bool, Box<dyn std::error::Error>> {
    if cmd == "character-edit-profile" {
        if state.workspace != Workspace::Characters
            || state
                .focused_registered_pane()
                .is_some_and(|pane| pane.source_key == "workspace:character-matrix")
        {
            let selected = character_workspace_profile_selection(state);
            state.switch_view_in_focused_window(Workspace::Characters)?;
            state.selected = selected;
            if let Some(pane) = state.focused_registered_pane_mut() {
                pane.source_key = "workspace:characters".into();
                pane.selected = selected;
            }
        }
        if state.app.list_characters()?.is_empty() {
            state.message = "Create a character first from Characters → New Character".into();
        } else if let Some(pane) = state.focused_registered_pane_mut() {
            pane.outline_detail_focused = true;
            pane.outline_detail_field = 0;
            state.message = "Character profile focused · ↑/↓ choose a field · Enter edits · Tab returns to cast".into();
        }
    } else if cmd == "character-relationship-inspector" {
        if state.workspace == Workspace::Characters
            && state
                .focused_registered_pane()
                .is_some_and(|pane| pane.source_key == "workspace:character-matrix")
        {
            if let Some(pane) = state.focused_registered_pane_mut() {
                pane.outline_detail_focused = true;
                pane.outline_detail_field = 0;
            }
            state.message = "Relationship details focused · ↑/↓ choose a field · Enter edits · Tab returns to matrix".into();
        } else {
            state.execute_legacy_palette_command("character-matrix")?;
        }
    } else if cmd == "character-profiles" {
        let selected = character_workspace_profile_selection(state);
        state.switch_view_in_focused_window(Workspace::Characters)?;
        state.selected = selected;
        if let Some(pane) = state.focused_registered_pane_mut() {
            pane.source_key = "workspace:characters".into();
            pane.outline_detail_focused = false;
            pane.selected = selected;
        }
        state.message =
            "Character profiles · ↑/↓ choose a character · Tab opens profile fields".into();
    } else if cmd == "character-group-role"
        || cmd == "character-group-flat"
        || cmd == "character-group-plotline"
    {
        let selected_character = state
            .focused_registered_pane()
            .and_then(|pane| character_workspace_selected_id(state, pane, pane.selected));
        let grouping = match cmd {
            "character-group-flat" => "alphabetical",
            "character-group-plotline" => "plotline",
            _ => "role",
        };
        let pane = state
            .focused_registered_pane_mut()
            .ok_or("the focused Characters pane is unavailable")?;
        pane.source_key = "workspace:characters".into();
        pane.character_group_by = grouping.into();
        pane.character_collapsed_groups.clear();
        pane.selected = 0;
        pane.outline_detail_focused = false;
        state.selected = 0;
        if let Some(character) = selected_character {
            state.restore_character_selection(character);
        }
        state.message = match grouping {
            "alphabetical" => "Cast shown as a flat alphabetical list".into(),
            "plotline" => {
                "Cast grouped by primary plotline · unassigned characters remain visible".into()
            }
            _ => "Cast grouped by role · Enter expands or collapses a group".into(),
        };
    } else if cmd == "character-group-custom" {
        let definitions = state
            .app
            .custom_field_definitions_for_owner(story_core::CustomFieldOwnerKind::Character)?
            .into_iter()
            .filter(|definition| {
                matches!(
                    definition.field_type,
                    story_core::FieldType::Text | story_core::FieldType::Enum
                )
            })
            .collect::<Vec<_>>();
        if definitions.is_empty() {
            state.message = "No categorical Character fields yet · add a Text or choice field in the Character profile first".into();
        } else {
            state.help_panel = Some(HelpPanel {
                title: "Group Characters By".into(),
                lines: definitions
                    .iter()
                    .map(|definition| definition.name.clone())
                    .collect(),
                scroll: 0,
            });
            state.message =
                "Choose an author-defined category · Enter groups the cast · Esc cancels".into();
        }
    } else if cmd == "character-search" {
        let selected_character = state
            .focused_registered_pane()
            .and_then(|pane| character_workspace_selected_id(state, pane, pane.selected));
        if let Some(pane) = state.focused_registered_pane_mut() {
            pane.character_search_restore_id = selected_character.map(|id| id.to_string());
        }
        state.mode = Some('/');
        state.prompt = state
            .focused_registered_pane()
            .map(|pane| pane.character_search_query.clone())
            .unwrap_or_default();
        state.prompt_cursor = grapheme_count(&state.prompt);
        state.message = "Find Characters · names, aliases, dossier and text metadata · Enter filters · Esc cancels".into();
    } else if cmd == "character-clear-search" {
        let selected_character = state
            .focused_registered_pane()
            .and_then(|pane| pane.character_search_restore_id.as_deref())
            .and_then(|id| uuid::Uuid::parse_str(id).ok())
            .map(story_core::CharacterId)
            .or_else(|| {
                state
                    .focused_registered_pane()
                    .and_then(|pane| character_workspace_selected_id(state, pane, pane.selected))
            });
        if let Some(pane) = state.focused_registered_pane_mut() {
            pane.character_search_query.clear();
            pane.character_search_restore_id = None;
            pane.selected = 0;
        }
        state.selected = 0;
        if let Some(character) = selected_character {
            state.restore_character_selection(character);
        }
        state.message = "Character search cleared".into();
    } else if let Some(rest) = cmd.strip_prefix("character-edit ") {
        let (field, value) = rest
            .split_once('|')
            .ok_or("choose a character profile field with Tab, then press Enter")?;
        let character = state
            .focused_registered_pane()
            .and_then(|pane| character_workspace_selected_id(state, pane, state.selected))
            .ok_or("select a character first")?;
        state
            .app
            .set_character_field(character, field.trim(), value.trim())?;
        state.message = format!(
            "Updated {} · {}",
            state.app.get_character(character)?.preferred_name,
            field.trim()
        );
        state.refresh()?;
        state.restore_character_selection(character);
    } else if cmd == "character-delete" {
        let character = state
            .focused_registered_pane()
            .and_then(|pane| character_workspace_selected_id(state, pane, state.selected))
            .ok_or("select a character first")?;
        let name = state.app.get_character(character)?.preferred_name;
        state.app.delete_character(character)?;
        state.refresh()?;
        state.message = format!("Deleted character {name}");
    } else if cmd == "character-scenes" {
        let character = state
            .focused_registered_pane()
            .and_then(|pane| character_workspace_selected_id(state, pane, state.selected))
            .ok_or("select a character first")?;
        state.switch_view_in_focused_window(Workspace::Characters)?;
        if let Some(pane) = state.focused_registered_pane_mut() {
            pane.source_key = format!("workspace:character-scenes:{character}");
            pane.selected = 0;
        }
        state.selected = 0;
        state.message =
            "Character scenes · ↑/↓ choose · Enter opens the manuscript scene · Esc returns".into();
    } else if cmd == "character-matrix" {
        state.switch_view_in_focused_window(Workspace::Characters)?;
        let character_count = state.app.list_characters()?.len();
        let first_cell = usize::from(character_count > 1);
        if let Some(pane) = state.focused_registered_pane_mut() {
            pane.source_key = "workspace:character-matrix".into();
            pane.selected = first_cell;
            pane.outline_detail_focused = false;
            pane.outline_detail_field = 0;
        }
        state.selected = first_cell;
        state.message = "Character Relationship Matrix · arrows move along source/target axes · diagonal is N/A · edit an empty or recorded off-diagonal cell".into();
    } else if let Some(rest) = cmd.strip_prefix("character-relationship-edit ") {
        let (field, value) = rest
            .split_once('|')
            .ok_or("select a relationship field in the Characters inspector and press Enter")?;
        let (source, target) = character_relationship_pair_at(&state.app, state.selected)?
            .ok_or("select a relationship cell first")?;
        if source == target {
            state.message =
                "The matrix diagonal is not applicable; select an off-diagonal cell".into();
            return Ok(true);
        }
        let selected_cell = state.selected;
        let mut relationship = state
            .app
            .character_relationships(source)?
            .into_iter()
            .find(|item| item.source_character_id == source && item.target_character_id == target)
            .unwrap_or_else(|| story_core::CharacterRelationship {
                source_character_id: source,
                target_character_id: target,
                public_relationship: String::new(),
                private_attitude: String::new(),
                hidden_agenda: String::new(),
                leverage: String::new(),
                trust: None,
                notes: String::new(),
            });
        match field.trim() {
                "public_relationship" => relationship.public_relationship = value.trim().into(),
                "private_attitude" => relationship.private_attitude = value.trim().into(),
                "hidden_agenda" => relationship.hidden_agenda = value.trim().into(),
                "leverage" => relationship.leverage = value.trim().into(),
                "trust" => relationship.trust = if value.trim().is_empty() { None } else { Some(value.trim().parse()?) },
                "notes" => relationship.notes = value.trim().into(),
                _ => return Err("relationship field must be public_relationship, private_attitude, hidden_agenda, leverage, trust, or notes".into()),
            }
        state.app.set_character_relationship(&relationship)?;
        state.message = "Directional relationship updated · reverse perspective unchanged".into();
        state.refresh()?;
        state.selected = selected_cell;
    } else if cmd == "character-relationship-delete" {
        let (source, target) = character_relationship_pair_at(&state.app, state.selected)?
            .ok_or("select a relationship cell first")?;
        if source == target {
            state.message =
                "The matrix diagonal is not applicable; no relationship was deleted".into();
            return Ok(true);
        }
        let selected_cell = state.selected;
        state.app.delete_character_relationship(source, target)?;
        state.message = "Selected directional relationship deleted".into();
        state.refresh()?;
        state.selected = selected_cell;
    } else if let Some(name) = cmd.strip_prefix("character ") {
        let default_role = state.focused_registered_pane().and_then(|pane| {
            if pane.character_group_by != "role" {
                return None;
            }
            let rows = character_workspace_rows_for_pane(state, pane);
            let row = rows.get(pane.selected)?;
            let role = row.group_key.clone().or_else(|| {
                row.character
                    .and_then(|id| state.app.get_character(id).ok())
                    .map(|character| character_role_name(&character.role).to_owned())
            })?;
            match role.as_str() {
                "Major" => Some("major"),
                "Supporting" => Some("supporting"),
                "Walk-on" => Some("walk_on"),
                _ => None,
            }
        });
        let id = state.app.create_character(name.trim())?;
        if let Some(role) = default_role {
            state.app.set_character_field(id, "role", role)?;
        }
        state.switch(Workspace::Characters);
        if let Some(pane) = state.focused_registered_pane_mut() {
            pane.source_key = "workspace:characters".into();
            pane.outline_detail_focused = false;
            pane.outline_detail_field = 0;
        }
        state.refresh()?;
        state.restore_character_selection(id);
        state.message = format!(
            "Created {} · Tab focuses profile fields · ↑/↓ choose · Enter edits",
            state.app.get_character(id)?.preferred_name
        );
    } else if let Some(rest) = cmd.strip_prefix("character-profile ") {
        let id = story_core::CharacterId(rest.trim().parse()?);
        let character = state.app.get_character(id)?;
        state.message = format!(
            "{} ({}) · {} · goals: {} · motivations: {} · aliases: {}",
            character.full_name,
            character.preferred_name,
            character.status,
            character.goals,
            character.motivations,
            character.aliases.join(", ")
        );
        state.switch(Workspace::StoryBible);
    } else if let Some(rest) = cmd.strip_prefix("character-set ") {
        let (identity, value) = rest
            .split_once('|')
            .ok_or("use character-set <character-uuid> <field> | <value>")?;
        let mut parts = identity.split_whitespace();
        let id = story_core::CharacterId(parts.next().ok_or("missing character UUID")?.parse()?);
        let field = parts.next().ok_or("missing character field")?;
        if parts.next().is_some() {
            return Err("character-set accepts one field name".into());
        }
        state.app.set_character_field(id, field, value.trim())?;
        state.message = format!("Updated character {id} field {field}");
    } else if let Some(rest) = cmd.strip_prefix("character-alias ") {
        let (identity, alias) = rest
            .split_once('|')
            .ok_or("use character-alias <character-uuid> | <alias>")?;
        let id = story_core::CharacterId(identity.trim().parse()?);
        state.app.add_character_alias(id, alias.trim())?;
        state.message = format!("Added alias for character {id}");
    } else if let Some(rest) = cmd.strip_prefix("character-un-alias ") {
        let (identity, alias) = rest
            .split_once('|')
            .ok_or("use character-un-alias <character-uuid> | <alias>")?;
        let id = story_core::CharacterId(identity.trim().parse()?);
        state.app.remove_character_alias(id, alias.trim())?;
        state.message = format!("Removed alias from character {id}");
    } else if let Some(name) = cmd.strip_prefix("location ") {
        let id = state.app.create_location(name.trim())?;
        state.selected = state.app.list_characters()?.len()
            + state
                .app
                .list_locations()?
                .iter()
                .position(|location| location.id == id)
                .ok_or("created location was not listed")?;
        state.switch(Workspace::StoryBible);
        state.message = format!("Created location {id}");
    } else if let Some(rest) = cmd.strip_prefix("character-link ") {
        let mut parts = rest.split_whitespace();
        let scene = SceneId(parts.next().ok_or("missing scene UUID")?.parse()?);
        let character =
            story_core::CharacterId(parts.next().ok_or("missing character UUID")?.parse()?);
        let role = parse_participation_role(parts.next().ok_or("missing participation role")?)?;
        state.app.link_character(scene, character, role)?;
        state.message = format!("Linked character {character} to scene {scene} as {role:?}");
    } else if let Some(rest) = cmd.strip_prefix("plotline-link ") {
        let mut parts = rest.split_whitespace();
        let scene = SceneId(parts.next().ok_or("missing scene UUID")?.parse()?);
        let plotline =
            story_core::PlotlineId(parts.next().ok_or("missing plotline UUID")?.parse()?);
        let policy = match parts.next().ok_or("specify overlap or equal attribution")? {
            "overlap" => story_core::WordAttributionPolicy::Overlap,
            "equal" => story_core::WordAttributionPolicy::EqualShare,
            value => return Err(format!("unknown word attribution policy: {value}").into()),
        };
        let role = parts.next().unwrap_or("advances").to_owned();
        let mut links = state.app.scene_plotline_links(scene)?;
        if links.iter().any(|link| link.plotline_id == plotline) {
            return Err("scene already belongs to that plotline".into());
        }
        links.push(story_core::ScenePlotline {
            plotline_id: plotline,
            role,
            share_basis_points: None,
        });
        state.app.set_scene_plotlines(scene, &links, policy)?;
        state.message = format!("Linked plotline {plotline} to scene {scene}");
    } else if let Some(rest) = cmd.strip_prefix("plotline-shares ") {
        let mut parts = rest.split_whitespace();
        let scene = SceneId(parts.next().ok_or("missing scene UUID")?.parse()?);
        let links = parts
            .map(|allocation| {
                let (id, share) = allocation
                    .split_once('=')
                    .ok_or("allocations use PLOTLINE-UUID=BASIS-POINTS")?;
                Ok(story_core::ScenePlotline {
                    plotline_id: story_core::PlotlineId(id.parse()?),
                    role: "advances".into(),
                    share_basis_points: Some(share.parse()?),
                })
            })
            .collect::<Result<Vec<_>, Box<dyn std::error::Error>>>()?;
        state.app.set_scene_plotlines(
            scene,
            &links,
            story_core::WordAttributionPolicy::AuthorShares,
        )?;
        state.message = format!("Saved author-defined plotline shares for scene {scene}");
    } else if let Some(rest) = cmd.strip_prefix("scene-field ") {
        let (identity, value) = rest
            .split_once('|')
            .ok_or("use scene-field <scene-uuid> <synopsis|purpose|goal|outcome> | <text>")?;
        let mut parts = identity.split_whitespace();
        let id = SceneId(parts.next().ok_or("missing scene UUID")?.parse()?);
        let field = parts.next().ok_or("missing scene field")?;
        let mut scene = state.app.get_scene(id)?.scene;
        let target = match field {
            "synopsis" => &mut scene.synopsis,
            "purpose" => &mut scene.purpose,
            "goal" => &mut scene.goal,
            "outcome" => &mut scene.outcome,
            _ => return Err(format!("unsupported core scene field: {field}").into()),
        };
        *target = value.trim().to_owned();
        state.app.update_scene_metadata(&scene)?;
        state.refresh()?;
        state.message = format!("Updated {field} for scene {id}");
    } else if let Some(name) = cmd.strip_prefix("plotline ") {
        let id = state.app.create_plotline(name.trim())?;
        state.selected = state.app.list_characters()?.len()
            + state.app.list_locations()?.len()
            + state
                .app
                .list_plotlines()?
                .iter()
                .position(|plotline| plotline.id == id)
                .ok_or("created plotline was not listed")?;
        state.switch(Workspace::StoryBible);
        state.message = format!("Created plotline {id}");
    } else if let Some(title) = cmd.strip_prefix("issue ") {
        let id = state.app.create_issue(title.trim())?;
        state.selected = state
            .app
            .list_issues()?
            .iter()
            .position(|issue| issue.id == id)
            .ok_or("created issue was not listed")?;
        state.switch(Workspace::Issues);
        state.message = format!("Created issue {id}");
    } else if let Some(rest) = cmd.strip_prefix("issue-link ") {
        let mut parts = rest.split_whitespace();
        let scene = SceneId(parts.next().ok_or("missing scene UUID")?.parse()?);
        let issue = story_core::IssueId(parts.next().ok_or("missing issue UUID")?.parse()?);
        state.app.link_issue(scene, issue)?;
        state.message = format!("Linked issue {issue} to scene {scene}");
    } else if let Some(rest) = cmd.strip_prefix("issue-status ") {
        let mut parts = rest.split_whitespace();
        let issue = story_core::IssueId(parts.next().ok_or("missing issue UUID")?.parse()?);
        let status = parts.next().ok_or("missing issue status")?;
        state.app.set_issue_status(issue, status)?;
        state.message = format!("Updated issue {issue} to {status}");
    } else {
        return Ok(false);
    }
    Ok(true)
}
