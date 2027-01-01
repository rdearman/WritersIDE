//! Destination discovery and state transitions for outline movement.
//!
//! Validation, insertion-position selection, and post-move reveal/selection
//! are kept together while persistence remains in `story-app` services.

use super::*;

impl AppState {
    pub(super) fn start_scene_move(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let structural_node = match self.workspace {
            Workspace::Outline => match outline_rows(self).get(self.selected) {
                Some(OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. }) => Some(*id),
                _ => None,
            },
            Workspace::Cards => self.selected_card_chapter.map(|(chapter, _)| chapter),
            _ => None,
        };
        if let Some(node) = structural_node {
            let destinations = self.author_structural_move_destinations(node)?;
            self.structural_move_target = Some(node);
            self.scene_move_target = None;
            self.selected = 0;
            self.mode = Some('M');
            self.prompt =
                "↑/↓ choose destination · Enter moves the whole branch · Esc cancels".into();
            self.message = format!(
                "Move “{}” into: {}",
                self.app
                    .list_structural_nodes()?
                    .into_iter()
                    .find(|candidate| candidate.id == node)
                    .map_or_else(|| "selected item".to_owned(), |candidate| candidate.title),
                destinations
                    .iter()
                    .map(|(_, label)| label.as_str())
                    .collect::<Vec<_>>()
                    .join("  |  ")
            );
            return Ok(());
        }
        if let Workspace::Outline = self.workspace
            && let Some(OutlineRow::ContentUnit(unit_id)) = outline_rows(self).get(self.selected)
        {
            let unit_id = *unit_id;
            let unit = self.app.get_content_unit(unit_id)?;
            let destinations = self.content_unit_move_destinations(unit_id)?;
            if destinations.is_empty() {
                self.message = match unit.kind {
                    story_core::ContentUnitKind::ChapterBody => {
                        "There are no other chapters to move this prose document to".into()
                    }
                    story_core::ContentUnitKind::SectionBody => {
                        "There are no other sections to move this prose document to".into()
                    }
                    _ => "This publication matter can only be reordered within its current list"
                        .into(),
                };
                return Ok(());
            }
            self.prose_move_target = Some(unit_id);
            self.scene_move_target = None;
            self.structural_move_target = None;
            self.selected = destinations
                .iter()
                .position(|(node, _)| Some(*node) == unit.parent_id)
                .unwrap_or(0);
            self.mode = Some('M');
            self.prompt = "↑/↓ choose destination · Enter moves prose · Esc cancels".into();
            self.message = format!(
                "Move ‘{}’ to: {}",
                unit.title,
                destinations
                    .iter()
                    .map(|(_, label)| label.as_str())
                    .collect::<Vec<_>>()
                    .join("  |  ")
            );
            return Ok(());
        }
        let Some(scene) = selected_scene_for_workspace(self) else {
            self.message = "Select a scene in the Outline before choosing Move Scene".into();
            return Ok(());
        };
        let destinations = self.author_scene_move_destinations(scene)?;
        self.scene_move_target = Some(scene);
        self.selected = destinations
            .iter()
            .position(|(parent, _)| {
                self.app.get_scene(scene).is_ok_and(|record| match parent {
                    OutlineDestination::Book => {
                        record.chapter_id.is_none() && record.parent_scene_id.is_none()
                    }
                    OutlineDestination::Structural(id) => record.chapter_id == Some(*id),
                    OutlineDestination::Scene(id) => record.parent_scene_id == Some(*id),
                })
            })
            .unwrap_or(0);
        self.mode = Some('M');
        self.prompt = "↑/↓ choose · Enter move · Esc cancel".into();
        self.message = format!(
            "Move “{}” to an outline item: {}",
            self.app.get_scene(scene)?.scene.title,
            destinations
                .iter()
                .map(|(_, label)| label.clone())
                .collect::<Vec<_>>()
                .join("  |  ")
        );
        Ok(())
    }

    pub(super) fn structural_move_destinations(
        &self,
        moving: NodeId,
    ) -> Result<OutlineMoveDestinations, Box<dyn std::error::Error>> {
        let nodes = self.app.list_structural_nodes()?;
        let placements = self.app.list_scene_placement_summaries(false)?;
        let Some(source) = nodes.iter().find(|node| node.id == moving) else {
            return Err("selected outline item no longer exists".into());
        };
        let mut descendant_nodes = BTreeSet::new();
        let mut descendant_scenes = BTreeSet::new();
        let mut frontier = vec![story_storage::OutlineParent::Structural(moving)];
        while let Some(parent) = frontier.pop() {
            for child in nodes.iter().filter(|node| match parent {
                story_storage::OutlineParent::Book => {
                    node.parent_id.is_none() && node.parent_scene_id.is_none()
                }
                story_storage::OutlineParent::Structural(id) => {
                    node.parent_id == Some(id) && node.parent_scene_id.is_none()
                }
                story_storage::OutlineParent::Scene(id) => {
                    node.parent_scene_id == Some(id) && node.parent_id.is_none()
                }
            }) {
                if descendant_nodes.insert(child.id) {
                    frontier.push(story_storage::OutlineParent::Structural(child.id));
                }
            }
            for child in placements.iter().filter(|placement| match parent {
                story_storage::OutlineParent::Book => {
                    placement.parent_id.is_none() && placement.parent_scene_id.is_none()
                }
                story_storage::OutlineParent::Structural(id) => {
                    placement.parent_id == Some(id) && placement.parent_scene_id.is_none()
                }
                story_storage::OutlineParent::Scene(id) => {
                    placement.parent_scene_id == Some(id) && placement.parent_id.is_none()
                }
            }) {
                if descendant_scenes.insert(child.scene_id) {
                    frontier.push(story_storage::OutlineParent::Scene(child.scene_id));
                }
            }
        }
        let mut destinations = vec![(OutlineDestination::Book, "Book root".to_owned())];
        destinations.extend(
            structural_nodes_in_outline_order(&nodes)?
                .into_iter()
                .filter(|node| node.id != moving && !descendant_nodes.contains(&node.id))
                .map(|node| {
                    let kind = if node.kind == "chapter" {
                        "Chapter"
                    } else {
                        "Section"
                    };
                    (
                        OutlineDestination::Structural(node.id),
                        format!("{kind}: {}", node.title),
                    )
                }),
        );
        for placement in placements
            .iter()
            .filter(|placement| !descendant_scenes.contains(&placement.scene_id))
        {
            let record = self.app.get_scene(placement.scene_id)?;
            destinations.push((
                OutlineDestination::Scene(placement.scene_id),
                format!("Scene: {}", record.scene.title),
            ));
        }
        // Keep every valid recursive destination in the shared list. The
        // author-facing list applies only structural type compatibility and
        // must retain Scene parents permitted by the Version 1.0 hierarchy.
        if source.kind != "section" && source.kind != "chapter" {
            return Err("this outline item cannot be moved as a structural branch".into());
        }
        Ok(destinations)
    }

    pub(super) fn author_structural_move_destinations(
        &self,
        moving: NodeId,
    ) -> Result<OutlineMoveDestinations, Box<dyn std::error::Error>> {
        let nodes = self.app.list_structural_nodes()?;
        let moving_kind = nodes
            .iter()
            .find(|node| node.id == moving)
            .map(|node| node.kind.as_str())
            .ok_or("selected outline item no longer exists")?;
        let sections = nodes
            .iter()
            .filter(|node| node.kind == "section")
            .map(|node| node.id)
            .collect::<BTreeSet<_>>();
        let chapters = nodes
            .iter()
            .filter(|node| node.kind == "chapter")
            .map(|node| node.id)
            .collect::<BTreeSet<_>>();
        Ok(self
            .structural_move_destinations(moving)?
            .into_iter()
            .filter(|(destination, _)| match destination {
                OutlineDestination::Book => true,
                OutlineDestination::Structural(id) => {
                    sections.contains(id) || (moving_kind == "section" && chapters.contains(id))
                }
                OutlineDestination::Scene(_) => true,
            })
            .collect())
    }

    pub(super) fn scene_move_destinations(
        &self,
        moving: SceneId,
    ) -> Result<OutlineMoveDestinations, Box<dyn std::error::Error>> {
        let nodes = self.app.list_structural_nodes()?;
        let placements = self.app.list_scene_placement_summaries(false)?;
        if !placements
            .iter()
            .any(|placement| placement.scene_id == moving)
        {
            return Err("selected Scene has no active outline placement".into());
        }
        let mut descendant_nodes = BTreeSet::new();
        let mut descendant_scenes = BTreeSet::new();
        let mut frontier = vec![story_storage::OutlineParent::Scene(moving)];
        while let Some(parent) = frontier.pop() {
            for child in nodes.iter().filter(|node| match parent {
                story_storage::OutlineParent::Book => {
                    node.parent_id.is_none() && node.parent_scene_id.is_none()
                }
                story_storage::OutlineParent::Structural(id) => {
                    node.parent_id == Some(id) && node.parent_scene_id.is_none()
                }
                story_storage::OutlineParent::Scene(id) => {
                    node.parent_scene_id == Some(id) && node.parent_id.is_none()
                }
            }) {
                if descendant_nodes.insert(child.id) {
                    frontier.push(story_storage::OutlineParent::Structural(child.id));
                }
            }
            for child in placements.iter().filter(|placement| match parent {
                story_storage::OutlineParent::Book => {
                    placement.parent_id.is_none() && placement.parent_scene_id.is_none()
                }
                story_storage::OutlineParent::Structural(id) => {
                    placement.parent_id == Some(id) && placement.parent_scene_id.is_none()
                }
                story_storage::OutlineParent::Scene(id) => {
                    placement.parent_scene_id == Some(id) && placement.parent_id.is_none()
                }
            }) {
                if descendant_scenes.insert(child.scene_id) {
                    frontier.push(story_storage::OutlineParent::Scene(child.scene_id));
                }
            }
        }
        let mut destinations = vec![(OutlineDestination::Book, "Book root".to_owned())];
        for node in structural_nodes_in_outline_order(&nodes)? {
            let kind = if node.kind == "chapter" {
                "Chapter"
            } else {
                "Section"
            };
            destinations.push((
                OutlineDestination::Structural(node.id),
                format!("{kind}: {}", node.title),
            ));
        }
        for placement in placements.iter().filter(|placement| {
            placement.scene_id != moving && !descendant_scenes.contains(&placement.scene_id)
        }) {
            let record = self.app.get_scene(placement.scene_id)?;
            destinations.push((
                OutlineDestination::Scene(placement.scene_id),
                format!("Scene: {}", record.scene.title),
            ));
        }
        destinations.retain(|(destination, _)| match destination {
            OutlineDestination::Structural(id) => !descendant_nodes.contains(id),
            _ => true,
        });
        Ok(destinations)
    }

    pub(super) fn author_scene_move_destinations(
        &self,
        moving: SceneId,
    ) -> Result<OutlineMoveDestinations, Box<dyn std::error::Error>> {
        self.scene_move_destinations(moving)
    }

    pub(super) fn outline_destination_insertion_position(
        &self,
        destination: OutlineDestination,
        excluded_node: Option<NodeId>,
        excluded_scene: Option<SceneId>,
    ) -> Result<u32, Box<dyn std::error::Error>> {
        let node_position = self
            .app
            .list_structural_nodes()?
            .iter()
            .filter(|node| Some(node.id) != excluded_node)
            .filter(|node| match destination {
                OutlineDestination::Book => {
                    node.parent_id.is_none() && node.parent_scene_id.is_none()
                }
                OutlineDestination::Structural(id) => {
                    node.parent_id == Some(id) && node.parent_scene_id.is_none()
                }
                OutlineDestination::Scene(id) => {
                    node.parent_scene_id == Some(id) && node.parent_id.is_none()
                }
            })
            .map(|node| node.position.saturating_add(1))
            .max()
            .unwrap_or(0);
        let scene_position = self
            .app
            .list_scene_placement_summaries(false)?
            .iter()
            .filter(|placement| Some(placement.scene_id) != excluded_scene)
            .filter(|placement| match destination {
                OutlineDestination::Book => {
                    placement.parent_id.is_none() && placement.parent_scene_id.is_none()
                }
                OutlineDestination::Structural(id) => {
                    placement.parent_id == Some(id) && placement.parent_scene_id.is_none()
                }
                OutlineDestination::Scene(id) => {
                    placement.parent_scene_id == Some(id) && placement.parent_id.is_none()
                }
            })
            .map(|placement| placement.position.saturating_add(1))
            .max()
            .unwrap_or(0);
        Ok(node_position.max(scene_position))
    }

    pub(super) fn content_unit_move_destinations(
        &self,
        moving: story_core::ContentUnitId,
    ) -> Result<Vec<(NodeId, String)>, Box<dyn std::error::Error>> {
        let unit = self.app.get_content_unit(moving)?;
        let required_kind = match unit.kind {
            story_core::ContentUnitKind::ChapterBody => "chapter",
            story_core::ContentUnitKind::SectionBody => "section",
            _ => return Ok(Vec::new()),
        };
        Ok(self
            .app
            .list_structural_nodes()?
            .into_iter()
            .filter(|node| node.kind == required_kind)
            .map(|node| (node.id, node.title))
            .collect())
    }

    pub(super) fn commit_prose_move_to_selected_destination(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let moving = self.prose_move_target.ok_or("no prose document selected")?;
        let destinations = self.content_unit_move_destinations(moving)?;
        let (parent, title) = destinations
            .get(self.selected)
            .cloned()
            .ok_or("no compatible outline destination selected")?;
        let unit = self.app.get_content_unit(moving)?;
        let position = self
            .app
            .list_content_units(false)?
            .iter()
            .filter(|candidate| candidate.parent_id == Some(parent) && candidate.id != moving)
            .count() as u32;
        self.app.move_content_unit(moving, Some(parent), position)?;
        self.refresh()?;
        self.selected = outline_rows(self)
            .iter()
            .position(|row| *row == OutlineRow::ContentUnit(moving))
            .unwrap_or(self.selected);
        self.prose_move_target = None;
        self.mode = None;
        self.prompt.clear();
        self.message = format!(
            "Moved ‘{}’ to ‘{title}’ · prose identity and content preserved",
            unit.title
        );
        Ok(())
    }

    pub(super) fn commit_structural_move_to_selected_destination(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let moving = self
            .structural_move_target
            .ok_or("no outline item is selected for moving")?;
        let destinations = self.author_structural_move_destinations(moving)?;
        let (parent, destination_label) = destinations
            .get(self.selected)
            .cloned()
            .ok_or("no valid destination is selected")?;
        let nodes = self.app.list_structural_nodes()?;
        let source = nodes
            .iter()
            .find(|node| node.id == moving)
            .ok_or("selected outline item no longer exists")?;
        let title = source.title.clone();
        let card_included = self
            .selected_card_chapter
            .map(|(_, included)| included)
            .unwrap_or(true);
        let position = self.outline_destination_insertion_position(parent, Some(moving), None)?;
        match parent {
            OutlineDestination::Book => self
                .app
                .move_structural_node_with_history(moving, None, position)?,
            OutlineDestination::Structural(parent) => {
                self.app
                    .move_structural_node_with_history(moving, Some(parent), position)?
            }
            OutlineDestination::Scene(parent) => self
                .app
                .move_structural_node_to_scene_with_history(moving, parent, position)?,
        }
        self.refresh()?;
        self.reveal_outline_destination(parent)?;
        if self.workspace == Workspace::Cards {
            self.selected_card_chapter = Some((moving, card_included));
        } else {
            self.selected = outline_rows(self)
                .iter()
                .position(|row| {
                    matches!(row, OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. } if *id == moving)
                })
                .unwrap_or(self.selected);
        }
        self.structural_move_target = None;
        self.mode = None;
        self.prompt.clear();
        self.message =
            format!("Moved “{title}” to {destination_label} · branch and identities preserved");
        Ok(())
    }

    pub(super) fn toggle_outline_node(
        &mut self,
        node: story_core::NodeId,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let valid_group = self
            .app
            .list_structural_nodes()?
            .iter()
            .find(|item| item.id == node)
            .is_some_and(|item| matches!(item.kind.as_str(), "chapter" | "section"));
        if !valid_group {
            return Err("outline toggle target must be a chapter or section".into());
        }
        let selected_scene = match outline_rows(self).get(self.selected) {
            Some(OutlineRow::Scene(scene)) => Some(*scene),
            _ => None,
        };
        if !self.collapsed_outline_nodes.insert(node) {
            self.collapsed_outline_nodes.remove(&node);
            self.message = "Outline group expanded".into();
        } else {
            self.message = "Outline group collapsed".into();
        }
        let rows = outline_rows(self);
        self.selected = selected_scene
            .and_then(|scene| rows.iter().position(|row| *row == OutlineRow::Scene(scene)))
            .or_else(|| {
                rows.iter()
                    .position(|row| matches!(row, OutlineRow::Chapter { id, .. } | OutlineRow::Section { id, .. } if *id == node))
            })
            .unwrap_or_else(|| self.selected.min(rows.len().saturating_sub(1)));
        self.save_session()?;
        Ok(())
    }
    pub(super) fn move_outline_horizontal(
        &mut self,
        expand: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let rows = outline_rows(self);
        let Some(row) = rows.get(self.selected).cloned() else {
            return Ok(());
        };
        if matches!(&row, OutlineRow::Book(_)) {
            if expand
                && self
                    .focused_registered_pane()
                    .is_some_and(|pane| pane.outline_book_collapsed)
            {
                let focused_id = self.pane_states.focused_id();
                if let Some(pane) = self.pane_states.get_mut(focused_id) {
                    pane.outline_book_collapsed = false;
                }
                self.message = "Book outline expanded".into();
                self.refresh()?;
                self.save_session()?;
                return Ok(());
            }
            if !expand {
                let focused_id = self.pane_states.focused_id();
                if let Some(pane) = self.pane_states.get_mut(focused_id) {
                    pane.outline_book_collapsed = true;
                }
                self.message = "Book outline collapsed".into();
                self.refresh()?;
                self.save_session()?;
                return Ok(());
            }
            let first_book_child =
                rows.iter()
                    .enumerate()
                    .skip(self.selected + 1)
                    .find_map(|(index, candidate)| {
                        let is_root_item = match candidate {
                            OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. } => self
                                .app
                                .list_structural_nodes()
                                .ok()?
                                .into_iter()
                                .find(|node| node.id == *id)?
                                .parent_id
                                .is_none(),
                            OutlineRow::Scene(id) => {
                                let scene = self.app.get_scene(*id).ok()?;
                                scene.chapter_id.is_none() && scene.position.is_some()
                            }
                            OutlineRow::ContentUnit(id) => {
                                self.app.get_content_unit(*id).ok()?.parent_id.is_none()
                            }
                            OutlineRow::Book(_) => false,
                        };
                        is_root_item.then_some(index)
                    });
            if let Some(index) = first_book_child {
                self.selected = index;
                self.message = "Moved to first Book item".into();
            } else {
                self.message = "The Book has no outline items yet".into();
            }
            self.save_session()?;
            return Ok(());
        }
        if let OutlineRow::Scene(scene_id) = &row {
            let scene_id = *scene_id;
            let record = self.app.get_scene(scene_id)?;
            let nodes = self.app.list_structural_nodes()?;
            let placements = self.app.list_scene_placement_summaries(false)?;
            let has_children = nodes
                .iter()
                .any(|node| node.parent_scene_id == Some(scene_id))
                || placements
                    .iter()
                    .any(|placement| placement.parent_scene_id == Some(scene_id));
            if expand {
                let focused_id = self.pane_states.focused_id();
                let was_collapsed = self
                    .pane_states
                    .get_mut(focused_id)
                    .is_some_and(|pane| pane.collapsed_outline_scenes.remove(&scene_id));
                if was_collapsed {
                    self.message = "Scene outline expanded".into();
                    self.refresh()?;
                } else {
                    let first_child = rows.iter().enumerate().skip(self.selected + 1).find_map(
                        |(index, candidate)| {
                            let is_child = match candidate {
                                OutlineRow::Scene(id) => placements.iter().any(|placement| {
                                    placement.scene_id == *id
                                        && placement.parent_scene_id == Some(scene_id)
                                }),
                                OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. } => {
                                    nodes.iter().any(|node| {
                                        node.id == *id && node.parent_scene_id == Some(scene_id)
                                    })
                                }
                                _ => false,
                            };
                            is_child.then_some(index)
                        },
                    );
                    if let Some(index) = first_child {
                        self.selected = index;
                        self.message = "Moved to first Scene child".into();
                    } else {
                        self.message = "Scene has no outline children".into();
                    }
                }
            } else if has_children {
                let focused_id = self.pane_states.focused_id();
                let pane = self
                    .pane_states
                    .get_mut(focused_id)
                    .ok_or_else(|| "focused Outline pane is no longer registered".to_owned())?;
                if pane.collapsed_outline_scenes.insert(scene_id) {
                    self.message = "Scene outline collapsed".into();
                    self.refresh()?;
                } else {
                    let parent_row = if let Some(parent) = record.parent_scene_id {
                        rows.iter()
                            .position(|candidate| *candidate == OutlineRow::Scene(parent))
                    } else if let Some(parent) = record.chapter_id {
                        rows.iter().position(|candidate| matches!(candidate,
                            OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. } if *id == parent))
                    } else {
                        rows.iter()
                            .position(|candidate| matches!(candidate, OutlineRow::Book(_)))
                    };
                    if let Some(index) = parent_row {
                        self.selected = index;
                        self.message = "Moved to parent outline item".into();
                    } else {
                        self.message = "Parent outline item is unavailable".into();
                    }
                }
            } else {
                let parent_row = if let Some(parent) = record.parent_scene_id {
                    rows.iter()
                        .position(|candidate| *candidate == OutlineRow::Scene(parent))
                } else if let Some(parent) = record.chapter_id {
                    rows.iter().position(|candidate| matches!(candidate,
                        OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. } if *id == parent))
                } else {
                    rows.iter()
                        .position(|candidate| matches!(candidate, OutlineRow::Book(_)))
                };
                if let Some(index) = parent_row {
                    self.selected = index;
                    self.message = "Moved to parent outline item".into();
                } else {
                    self.message = "Scene has no visible parent".into();
                }
            }
            self.save_session()?;
            return Ok(());
        }
        if !expand {
            let is_direct_book_child = match &row {
                OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. } => self
                    .app
                    .list_structural_nodes()?
                    .into_iter()
                    .find(|node| node.id == *id)
                    .is_some_and(|node| node.parent_id.is_none()),
                OutlineRow::Scene(id) => {
                    let scene = self.app.get_scene(*id)?;
                    scene.chapter_id.is_none()
                        && scene.parent_scene_id.is_none()
                        && scene.position.is_some()
                }
                OutlineRow::ContentUnit(id) => self.app.get_content_unit(*id)?.parent_id.is_none(),
                OutlineRow::Book(_) => false,
            };
            let is_structural_container =
                matches!(row, OutlineRow::Section { .. } | OutlineRow::Chapter { .. });
            let is_already_collapsed = match row {
                OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. } => {
                    self.collapsed_outline_nodes.contains(&id)
                }
                _ => false,
            };
            if is_direct_book_child
                && (!is_structural_container || is_already_collapsed)
                && let Some(book_index) = rows
                    .iter()
                    .position(|candidate| matches!(candidate, OutlineRow::Book(_)))
            {
                self.selected = book_index;
                self.message = "Moved to Book root".into();
                self.save_session()?;
                return Ok(());
            }
        }
        let structural = matches!(row, OutlineRow::Section { .. } | OutlineRow::Chapter { .. });
        let current_node = match row {
            OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. } => Some(id),
            OutlineRow::Scene(id) => self.app.get_scene(id)?.chapter_id,
            OutlineRow::ContentUnit(id) => self.app.get_content_unit(id)?.parent_id,
            OutlineRow::Book(_) => None,
        };
        if expand {
            if let Some(id) = current_node.filter(|_| structural)
                && self.collapsed_outline_nodes.remove(&id)
            {
                self.message = "Outline group expanded".into();
            } else {
                let parent = current_node.filter(|_| structural);
                let direct_child = rows.iter().enumerate().skip(self.selected + 1).find_map(
                    |(index, candidate)| {
                        let child_parent = match candidate {
                            OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. } => {
                                self.app
                                    .list_structural_nodes()
                                    .ok()?
                                    .into_iter()
                                    .find(|node| node.id == *id)?
                                    .parent_id
                            }
                            OutlineRow::Scene(id) => self.app.get_scene(*id).ok()?.chapter_id,
                            OutlineRow::ContentUnit(id) => {
                                self.app.get_content_unit(*id).ok()?.parent_id
                            }
                            OutlineRow::Book(_) => None,
                        };
                        (parent.is_some() && child_parent == parent).then_some(index)
                    },
                );
                if let Some(index) = direct_child {
                    self.selected = index;
                    self.message = "Moved to first child".into();
                } else {
                    self.message = "No child item to open".into();
                }
            }
        } else if structural
            && current_node.is_some_and(|id| !self.collapsed_outline_nodes.contains(&id))
        {
            let id = current_node.unwrap();
            self.collapsed_outline_nodes.insert(id);
            self.message = "Outline group collapsed".into();
        } else {
            let parent = match row {
                OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. } => self
                    .app
                    .list_structural_nodes()?
                    .into_iter()
                    .find(|node| node.id == id)
                    .and_then(|node| node.parent_id),
                OutlineRow::Scene(id) => self.app.get_scene(id)?.chapter_id,
                OutlineRow::ContentUnit(id) => self.app.get_content_unit(id)?.parent_id,
                OutlineRow::Book(_) => None,
            };
            if let Some(parent) = parent
                && let Some(index) = outline_rows(self).iter().position(|candidate| matches!(candidate,
                    OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. } if *id == parent
                ))
            {
                self.selected = index;
                self.message = "Moved to parent".into();
            } else {
                self.message = "Already at the manuscript root".into();
            }
        }
        self.save_session()?;
        Ok(())
    }
}
