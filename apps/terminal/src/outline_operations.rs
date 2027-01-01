use super::*;

pub(super) fn handle_bulk_insert_key(
    s: &mut AppState,
    k: crossterm::event::KeyEvent,
) -> Result<bool, Box<dyn std::error::Error>> {
    if s.bulk_node_insert.is_some() {
        match k.code {
            KeyCode::Esc => {
                s.bulk_node_insert = None;
                s.message = "Multiple insertion cancelled · outline unchanged".into();
            }
            KeyCode::Tab | KeyCode::BackTab => {
                if let Some(dialog) = s.bulk_node_insert.as_mut() {
                    dialog.focus = if k.code == KeyCode::BackTab
                        || k.modifiers.contains(KeyModifiers::SHIFT)
                    {
                        (dialog.focus + 5) % 6
                    } else {
                        (dialog.focus + 1) % 6
                    };
                }
            }
            KeyCode::Up | KeyCode::Down | KeyCode::Char(' ')
                if s.bulk_node_insert
                    .as_ref()
                    .is_some_and(|dialog| dialog.focus == 0) =>
            {
                let next_kind = s.bulk_node_insert.as_ref().unwrap().kind.next();
                let (parent, position) = bulk_node_location(s, next_kind)?;
                if let Some(dialog) = s.bulk_node_insert.as_mut() {
                    dialog.kind = next_kind;
                    dialog.parent = parent;
                    dialog.position = position;
                    dialog.pattern = format!("{} {{n}}", next_kind.label());
                }
            }
            KeyCode::Backspace => {
                if let Some(dialog) = s.bulk_node_insert.as_mut() {
                    match dialog.focus {
                        1 => {
                            dialog.count.pop();
                        }
                        2 => {
                            dialog.pattern.pop();
                        }
                        3 => {
                            dialog.first_number.pop();
                        }
                        4 => {
                            dialog.scenes_per_chapter.pop();
                        }
                        5 => {
                            dialog.scene_pattern.pop();
                        }
                        _ => {}
                    }
                }
            }
            KeyCode::Enter => s.finish_bulk_node_insert()?,
            KeyCode::Char(character) if !k.modifiers.contains(KeyModifiers::CONTROL) => {
                if let Some(dialog) = s.bulk_node_insert.as_mut() {
                    match dialog.focus {
                        1 if character.is_ascii_digit() => dialog.count.push(character),
                        2 => dialog.pattern.push(character),
                        3 if character.is_ascii_digit() => dialog.first_number.push(character),
                        4 if character.is_ascii_digit() => {
                            dialog.scenes_per_chapter.push(character)
                        }
                        5 => dialog.scene_pattern.push(character),
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        return Ok(true);
    }
    Ok(false)
}

pub(super) fn handle_structural_conversion_key(
    s: &mut AppState,
    k: crossterm::event::KeyEvent,
) -> Result<bool, Box<dyn std::error::Error>> {
    if s.structural_conversion.is_some() {
        match k.code {
            KeyCode::Esc => {
                s.structural_conversion = None;
                s.message = "Conversion cancelled · outline unchanged".into();
            }
            KeyCode::Up | KeyCode::Down => {
                if let Some(dialog) = s.structural_conversion.as_mut()
                    && !dialog.choices.is_empty()
                {
                    dialog.selected = if k.code == KeyCode::Up {
                        (dialog.selected + dialog.choices.len() - 1) % dialog.choices.len()
                    } else {
                        (dialog.selected + 1) % dialog.choices.len()
                    };
                }
            }
            KeyCode::Enter | KeyCode::Char(' ') => s.finish_structural_conversion()?,
            _ => {}
        }
        return Ok(true);
    }
    Ok(false)
}

impl AppState {
    pub(super) fn create_empty_chapter_at_selection(
        &mut self,
        title: &str,
    ) -> Result<story_core::NodeId, Box<dyn std::error::Error>> {
        let nodes = self
            .app
            .list_structural_nodes()
            .map_err(|error| error.to_string())?;
        let selection_workspace = self
            .focused_registered_pane()
            .map(|pane| pane.workspace)
            .unwrap_or(self.workspace);
        let focused_card_chapter = (selection_workspace == Workspace::Cards)
            .then(|| {
                self.focused_registered_pane()
                    .and_then(|pane| pane.selected_card_chapter)
                    .or(self.selected_card_chapter)
            })
            .flatten();
        let outline_row = if selection_workspace == Workspace::Outline {
            focused_outline_row(self).or_else(|| outline_rows(self).get(self.selected).cloned())
        } else {
            None
        };
        let selected_scene = match selection_workspace {
            Workspace::Outline => match outline_row.as_ref() {
                Some(OutlineRow::Scene(id)) => Some(*id),
                _ => None,
            },
            Workspace::Cards if focused_card_chapter.is_none() => {
                selected_scene_for_workspace(self)
            }
            _ => None,
        };
        let selected_scene_parent =
            selected_scene.and_then(|id| self.app.get_scene(id).ok()?.chapter_id);
        let selected_scene_chapter = selected_scene_parent.filter(|id| {
            nodes
                .iter()
                .any(|node| node.id == *id && node.kind == "chapter")
        });
        let selected_scene_section = selected_scene_parent.filter(|id| {
            nodes
                .iter()
                .any(|node| node.id == *id && node.kind == "section")
        });
        let outline_node = if selection_workspace == Workspace::Outline {
            match outline_row.as_ref() {
                Some(OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. }) => Some(*id),
                Some(OutlineRow::ContentUnit(id)) => self.app.get_content_unit(*id)?.parent_id,
                Some(OutlineRow::Scene(_)) => selected_scene_section,
                Some(OutlineRow::Book(_)) => None,
                None => None,
            }
        } else {
            None
        };
        let selected_node = match selection_workspace {
            Workspace::Cards => focused_card_chapter
                .map(|(chapter, _)| chapter)
                .or(selected_scene_section),
            Workspace::Outline => outline_node,
            _ => selected_scene_for_workspace(self)
                .and_then(|scene| self.app.get_scene(scene).ok()?.chapter_id),
        };
        let selected_chapter = focused_card_chapter
            .map(|(chapter, _)| chapter)
            .or_else(|| match outline_row.as_ref() {
                Some(OutlineRow::Chapter { id, .. }) => Some(*id),
                Some(OutlineRow::ContentUnit(id)) => self
                    .app
                    .get_content_unit(*id)
                    .ok()?
                    .parent_id
                    .filter(|parent| {
                        nodes
                            .iter()
                            .any(|node| node.id == *parent && node.kind == "chapter")
                    }),
                _ => None,
            })
            .or(selected_scene_chapter);
        let anchor = selected_node.and_then(|id| nodes.iter().find(|node| node.id == id));
        let chapter = if let Some(scene_id) = selected_scene {
            let destination = OutlineDestination::Scene(scene_id);
            self.app.create_structural_node_under_scene(
                scene_id,
                story_core::NodeKind::Chapter,
                title.trim(),
                self.next_mixed_outline_position(destination)?,
            )?
        } else if let Some(selected_chapter) = selected_chapter {
            let selected = nodes
                .iter()
                .find(|node| node.id == selected_chapter)
                .ok_or("selected Chapter is no longer present")?;
            let destination = selected
                .parent_scene_id
                .map(OutlineDestination::Scene)
                .or_else(|| selected.parent_id.map(OutlineDestination::Structural))
                .unwrap_or(OutlineDestination::Book);
            let insertion = self.mixed_outline_position_after(
                destination,
                MixedOutlineSibling::Structural(selected_chapter),
            )?;
            match destination {
                OutlineDestination::Book => {
                    self.app.create_chapter(None, title.trim(), insertion)?
                }
                OutlineDestination::Structural(parent) => {
                    self.app
                        .create_chapter(Some(parent), title.trim(), insertion)?
                }
                OutlineDestination::Scene(parent) => self.app.create_structural_node_under_scene(
                    parent,
                    story_core::NodeKind::Chapter,
                    title.trim(),
                    insertion,
                )?,
            }
        } else {
            let parent = anchor.map(|node| node.id);
            let destination =
                parent.map_or(OutlineDestination::Book, OutlineDestination::Structural);
            let insertion = self.next_mixed_outline_position(destination)?;
            self.app.create_chapter(parent, title.trim(), insertion)?
        };
        self.refresh()?;
        if selection_workspace == Workspace::Cards {
            self.selected_card_chapter = Some((chapter, true));
        } else {
            self.workspace = Workspace::Outline;
            self.select_outline_item(OutlineRow::Chapter {
                id: chapter,
                title: title.trim().to_owned(),
                scene_count: 0,
                collapsed: false,
            });
        }
        self.message = format!("Created empty chapter “{}”", title.trim());
        Ok(chapter)
    }

    pub(super) fn create_section_at_selection(
        &mut self,
        title: &str,
    ) -> Result<story_core::NodeId, Box<dyn std::error::Error>> {
        let nodes = self
            .app
            .list_structural_nodes()
            .map_err(|error| error.to_string())?;
        let selection_workspace = self
            .focused_registered_pane()
            .map(|pane| pane.workspace)
            .unwrap_or(self.workspace);
        let focused_card_chapter = (selection_workspace == Workspace::Cards)
            .then(|| {
                self.focused_registered_pane()
                    .and_then(|pane| pane.selected_card_chapter)
                    .or(self.selected_card_chapter)
            })
            .flatten();
        let outline_row = if selection_workspace == Workspace::Outline {
            focused_outline_row(self).or_else(|| outline_rows(self).get(self.selected).cloned())
        } else {
            None
        };
        let selected_scene = match selection_workspace {
            Workspace::Outline => match outline_row.as_ref() {
                Some(OutlineRow::Scene(id)) => Some(*id),
                _ => None,
            },
            Workspace::Cards if focused_card_chapter.is_none() => {
                selected_scene_for_workspace(self)
            }
            Workspace::Cards => None,
            _ => selected_scene_for_workspace(self),
        };
        let selected_node = match (selection_workspace, outline_row.as_ref()) {
            (Workspace::Cards, _) => focused_card_chapter.map(|(chapter, _)| chapter),
            (Workspace::Outline, Some(OutlineRow::Section { id, .. })) => Some(*id),
            (Workspace::Outline, Some(OutlineRow::Chapter { id, .. })) => Some(*id),
            (Workspace::Outline, Some(OutlineRow::ContentUnit(id))) => {
                self.app.get_content_unit(*id)?.parent_id
            }
            _ => None,
        };

        let (destination, position) = if let Some(scene_id) = selected_scene {
            let destination = OutlineDestination::Scene(scene_id);
            (destination, self.next_mixed_outline_position(destination)?)
        } else if let Some(node_id) = selected_node {
            let node = nodes
                .iter()
                .find(|node| node.id == node_id)
                .ok_or("selected outline item is no longer present")?;
            if node.kind == "chapter" {
                let parent = node
                    .parent_scene_id
                    .map(OutlineDestination::Scene)
                    .or_else(|| node.parent_id.map(OutlineDestination::Structural))
                    .unwrap_or(OutlineDestination::Book);
                (
                    parent,
                    self.mixed_outline_position_after(
                        parent,
                        MixedOutlineSibling::Structural(node.id),
                    )?,
                )
            } else {
                let destination = OutlineDestination::Structural(node.id);
                (destination, self.next_mixed_outline_position(destination)?)
            }
        } else {
            let destination = OutlineDestination::Book;
            (destination, self.next_mixed_outline_position(destination)?)
        };
        let section = match destination {
            OutlineDestination::Book => self.app.create_structural_node(
                None,
                story_core::NodeKind::Section,
                title.trim(),
                position,
            )?,
            OutlineDestination::Structural(parent) => self.app.create_structural_node(
                Some(parent),
                story_core::NodeKind::Section,
                title.trim(),
                position,
            )?,
            OutlineDestination::Scene(parent) => self.app.create_structural_node_under_scene(
                parent,
                story_core::NodeKind::Section,
                title.trim(),
                position,
            )?,
        };
        self.refresh()?;
        self.reveal_outline_destination(destination)?;
        if selection_workspace == Workspace::Cards {
            // Sections are structural headings in the shared outline; switch
            // to its tree presentation so the newly created child is visible.
            self.workspace = Workspace::Outline;
            self.selected_card_chapter = None;
        }
        self.workspace = Workspace::Outline;
        self.select_outline_item(OutlineRow::Section {
            id: section,
            title: title.trim().to_owned(),
            collapsed: false,
        });
        self.message = format!("Created section ‘{}’", title.trim());
        Ok(section)
    }
    pub(super) fn toggle_scene_card_inclusion(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if !is_manuscript_outliner(self.workspace) {
            return Err("open the manuscript Outline to change scene inclusion".into());
        }
        if self.removed_scenes_list {
            self.message = "Restore the scene before changing whether it is included".into();
            return Ok(());
        }
        let scene = selected_scene_for_workspace(self).ok_or("select a scene first")?;
        let included = self.app.scene_is_included(scene)?;
        self.app.set_scene_included(scene, !included)?;
        self.select_scene_in_current_outliner(scene);
        let title = self.app.get_scene(scene)?.scene.title;
        self.message = if included {
            format!("Moved “{title}” to Excluded · its text and metadata are retained")
        } else if self.app.get_scene(scene)?.chapter_id.is_none() {
            format!("Moved “{title}” to Included · unplaced; assign a chapter before Compile")
        } else {
            format!("Moved “{title}” to Included · it will appear in Compile")
        };
        Ok(())
    }
    pub(super) fn select_scene_in_current_outliner(&mut self, scene: SceneId) {
        let pane_id = self.pane_states.focused_id();
        let pane_workspace = self
            .pane_states
            .get(pane_id)
            .map(|pane| pane.workspace)
            .unwrap_or(self.workspace);
        match if self.workspace == Workspace::Outline {
            Workspace::Outline
        } else {
            pane_workspace
        } {
            Workspace::Outline => self.select_outline_item(OutlineRow::Scene(scene)),
            Workspace::Cards => {
                let Some(pane) = self.pane_states.get(pane_id) else {
                    self.selected = scene_card_ids(self)
                        .iter()
                        .position(|candidate| *candidate == scene)
                        .unwrap_or(self.selected);
                    return;
                };
                let selected = scene_card_ids_for_pane(self, pane)
                    .iter()
                    .position(|candidate| *candidate == scene);
                if let Some(selected) = selected {
                    self.selected = selected;
                    if let Some(pane) = self.pane_states.get_mut(pane_id) {
                        pane.selected = selected;
                        pane.selection_key = Some(format!("scene:{scene}"));
                    }
                }
            }
            _ => {}
        }
    }

    pub(super) fn select_outline_item(&mut self, item: OutlineRow) {
        let pane_id = self.pane_states.focused_id();
        let rows = match self.pane_states.get(pane_id) {
            Some(pane) => outline_rows_for_pane(self, pane),
            None if self.workspace == Workspace::Outline => outline_rows(self),
            None => return,
        };
        let row_matches = |row: &OutlineRow| match (&item, row) {
            (OutlineRow::Book(left), OutlineRow::Book(right)) => left == right,
            (OutlineRow::Section { id: left, .. }, OutlineRow::Section { id: right, .. })
            | (OutlineRow::Chapter { id: left, .. }, OutlineRow::Chapter { id: right, .. }) => {
                left == right
            }
            (OutlineRow::Scene(left), OutlineRow::Scene(right)) => left == right,
            (OutlineRow::ContentUnit(left), OutlineRow::ContentUnit(right)) => left == right,
            _ => false,
        };
        let Some(selected) = rows.iter().position(row_matches) else {
            return;
        };
        let selection_key = rows.get(selected).map(outline_row_selection_key);
        self.selected = selected;
        if let Some(pane) = self.pane_states.get_mut(pane_id) {
            pane.selected = selected;
            pane.selection_key = selection_key;
            pane.scroll = selected;
        }
    }

    /// Expand the ancestry of an outline destination in the focused Outliner
    /// only, so a successful structural move cannot leave its selection
    /// hidden inside a collapsed branch.
    pub(super) fn reveal_outline_ancestors(
        &mut self,
        parent: Option<story_core::NodeId>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let nodes = self.app.list_structural_nodes()?;
        let mut next = parent;
        let mut visited = BTreeSet::new();
        while let Some(node_id) = next {
            if !visited.insert(node_id) {
                return Err("outline hierarchy contains a parent cycle".into());
            }
            let Some(node) = nodes.iter().find(|node| node.id == node_id) else {
                return Err("moved outline parent is no longer present".into());
            };
            let pane_id = self.pane_states.focused_id();
            let pane = self
                .pane_states
                .get_mut(pane_id)
                .ok_or("focused outline pane is no longer registered")?;
            pane.collapsed_outline_nodes.remove(&node_id);
            next = node.parent_id;
        }
        Ok(())
    }

    pub(super) fn reveal_outline_destination(
        &mut self,
        destination: OutlineDestination,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let nodes = self.app.list_structural_nodes()?;
        let scenes = self.app.list_scene_placement_summaries(false)?;
        let pane_id = self.pane_states.focused_id();
        let pane = self
            .pane_states
            .get_mut(pane_id)
            .ok_or("focused outline pane is no longer registered")?;
        let mut parent = destination;
        let mut visited = BTreeSet::new();
        loop {
            match parent {
                OutlineDestination::Book => break,
                OutlineDestination::Structural(id) => {
                    if !visited.insert(OutlineDestination::Structural(id)) {
                        return Err("outline hierarchy contains a parent cycle".into());
                    }
                    let Some(node) = nodes.iter().find(|node| node.id == id) else {
                        return Err("moved outline parent is no longer present".into());
                    };
                    pane.collapsed_outline_nodes.remove(&id);
                    parent = if let Some(scene) = node.parent_scene_id {
                        OutlineDestination::Scene(scene)
                    } else if let Some(node) = node.parent_id {
                        OutlineDestination::Structural(node)
                    } else {
                        OutlineDestination::Book
                    };
                }
                OutlineDestination::Scene(id) => {
                    if !visited.insert(OutlineDestination::Scene(id)) {
                        return Err("outline hierarchy contains a parent cycle".into());
                    }
                    pane.collapsed_outline_scenes.remove(&id);
                    let Some(placement) = scenes.iter().find(|scene| scene.scene_id == id) else {
                        return Err("moved Scene parent is no longer present".into());
                    };
                    parent = if let Some(scene) = placement.parent_scene_id {
                        OutlineDestination::Scene(scene)
                    } else if let Some(node) = placement.parent_id {
                        OutlineDestination::Structural(node)
                    } else {
                        OutlineDestination::Book
                    };
                }
            }
        }
        Ok(())
    }

    pub(super) fn mixed_outline_siblings(
        &self,
        parent: Option<NodeId>,
    ) -> Result<Vec<(u32, MixedOutlineSibling)>, Box<dyn std::error::Error>> {
        let parent = parent.map_or(OutlineDestination::Book, OutlineDestination::Structural);
        self.mixed_outline_siblings_at(parent)
    }

    pub(super) fn mixed_outline_siblings_at(
        &self,
        parent: OutlineDestination,
    ) -> Result<Vec<(u32, MixedOutlineSibling)>, Box<dyn std::error::Error>> {
        let (structural_parent, scene_parent) = match parent {
            OutlineDestination::Book => (None, None),
            OutlineDestination::Structural(id) => (Some(id), None),
            OutlineDestination::Scene(id) => (None, Some(id)),
        };
        let mut siblings = self
            .app
            .list_structural_nodes()?
            .into_iter()
            .filter(|node| {
                node.parent_id == structural_parent && node.parent_scene_id == scene_parent
            })
            .map(|node| (node.position, MixedOutlineSibling::Structural(node.id)))
            .chain(
                self.app
                    .list_scene_placement_summaries(false)?
                    .into_iter()
                    .filter(|scene| {
                        scene.parent_id == structural_parent
                            && scene.parent_scene_id == scene_parent
                    })
                    .map(|scene| (scene.position, MixedOutlineSibling::Scene(scene.scene_id))),
            )
            .collect::<Vec<_>>();
        siblings.sort_by_key(|(position, item)| {
            let identity = match item {
                MixedOutlineSibling::Scene(id) => id.to_string(),
                MixedOutlineSibling::Structural(id) => id.to_string(),
            };
            (*position, identity)
        });
        Ok(siblings)
    }

    pub(super) fn next_mixed_outline_position(
        &self,
        parent: OutlineDestination,
    ) -> Result<u32, Box<dyn std::error::Error>> {
        u32::try_from(self.mixed_outline_siblings_at(parent)?.len())
            .map_err(|_| "outline contains more items than can be positioned".into())
    }

    pub(super) fn mixed_outline_position_after(
        &self,
        parent: OutlineDestination,
        item: MixedOutlineSibling,
    ) -> Result<u32, Box<dyn std::error::Error>> {
        let siblings = self.mixed_outline_siblings_at(parent)?;
        let index = siblings
            .iter()
            .position(|(_, sibling)| *sibling == item)
            .ok_or("selected outline item is no longer among its siblings")?;
        u32::try_from(index + 1)
            .map_err(|_| "outline contains more items than can be positioned".into())
    }

    pub(super) fn ordered_outline_containers(
        &self,
    ) -> Result<OutlineContainerOrder, Box<dyn std::error::Error>> {
        let nodes = self.app.list_structural_nodes()?;
        let scenes = self.app.list_scene_placement_summaries(false)?;
        let mut children: BTreeMap<OutlineDestination, Vec<(u32, OutlineDestination)>> =
            BTreeMap::new();
        let mut parents = BTreeMap::new();
        for node in &nodes {
            let parent = if let Some(scene) = node.parent_scene_id {
                OutlineDestination::Scene(scene)
            } else if let Some(node) = node.parent_id {
                OutlineDestination::Structural(node)
            } else {
                OutlineDestination::Book
            };
            let item = OutlineDestination::Structural(node.id);
            parents.insert(item, parent);
            children
                .entry(parent)
                .or_default()
                .push((node.position, item));
        }
        for scene in &scenes {
            let parent = if let Some(scene) = scene.parent_scene_id {
                OutlineDestination::Scene(scene)
            } else if let Some(node) = scene.parent_id {
                OutlineDestination::Structural(node)
            } else {
                OutlineDestination::Book
            };
            let item = OutlineDestination::Scene(scene.scene_id);
            parents.insert(item, parent);
            children
                .entry(parent)
                .or_default()
                .push((scene.position, item));
        }
        for siblings in children.values_mut() {
            siblings.sort_by_key(|(position, item)| (*position, format!("{item:?}")));
        }

        let mut ordered = vec![OutlineDestination::Book];
        let mut visited = BTreeSet::new();
        let mut stack = children
            .get(&OutlineDestination::Book)
            .into_iter()
            .flatten()
            .rev()
            .map(|(_, item)| *item)
            .collect::<Vec<_>>();
        while let Some(item) = stack.pop() {
            if !visited.insert(item) {
                return Err(
                    "outline hierarchy contains a parent cycle or duplicate identity".into(),
                );
            }
            if !parents.contains_key(&item) {
                return Err("outline item has no recorded parent".into());
            }
            ordered.push(item);
            stack.extend(
                children
                    .get(&item)
                    .into_iter()
                    .flatten()
                    .rev()
                    .map(|(_, child)| *child),
            );
        }
        if visited.len() != nodes.len() + scenes.len() {
            return Err("outline hierarchy contains an unreachable container".into());
        }
        Ok(OutlineContainerOrder { ordered, parents })
    }

    pub(super) fn outline_destination_is_within_scene_subtree(
        &self,
        destination: OutlineDestination,
        scene: SceneId,
        parents: &BTreeMap<OutlineDestination, OutlineDestination>,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        let mut current = destination;
        let mut visited = BTreeSet::new();
        loop {
            if current == OutlineDestination::Scene(scene) {
                return Ok(true);
            }
            if current == OutlineDestination::Book {
                return Ok(false);
            }
            if !visited.insert(current) {
                return Err("outline hierarchy contains a parent cycle".into());
            }
            current = *parents
                .get(&current)
                .ok_or("outline destination is no longer present")?;
        }
    }

    pub(super) fn move_scene_to_outline_destination(
        &mut self,
        scene: SceneId,
        destination: OutlineDestination,
        position: u32,
    ) -> Result<(), Box<dyn std::error::Error>> {
        match destination {
            OutlineDestination::Book => self.app.move_scene_to_book(scene, position)?,
            OutlineDestination::Structural(parent) => {
                self.app.move_scene(scene, parent, position)?
            }
            OutlineDestination::Scene(parent) => {
                self.app.move_scene_to_scene(scene, parent, position)?
            }
        }
        Ok(())
    }

    pub(super) fn move_scene_card(
        &mut self,
        direction: isize,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.removed_scenes_list {
            self.message = "Restore the scene before changing its manuscript position".into();
            return Ok(());
        }
        let scene = selected_scene_for_workspace(self).ok_or("select a scene first")?;
        let record = self.app.get_scene(scene)?;
        if record.position.is_some() {
            let outline_parent = if let Some(parent) = record.parent_scene_id {
                OutlineDestination::Scene(parent)
            } else if let Some(parent) = record.chapter_id {
                OutlineDestination::Structural(parent)
            } else {
                OutlineDestination::Book
            };
            let siblings = self.mixed_outline_siblings_at(outline_parent)?;
            let current = siblings
                .iter()
                .position(
                    |(_, item)| matches!(item, MixedOutlineSibling::Scene(id) if *id == scene),
                )
                .ok_or("selected Scene is missing from its mixed outline siblings")?;
            let target_index = if direction < 0 {
                current.checked_sub(1)
            } else {
                (current + 1 < siblings.len()).then_some(current + 1)
            };
            if target_index.is_some() {
                self.app.move_outline_selection_one_position(
                    &[story_storage::OutlineItemIdentity::Scene(scene)],
                    direction > 0,
                )?;
                self.refresh()?;
                if self.workspace == Workspace::Outline {
                    self.reveal_outline_destination(outline_parent)?;
                }
                self.select_scene_in_current_outliner(scene);
                self.message = if direction < 0 {
                    "Moved Scene earlier among mixed outline siblings · selection kept with this Scene"
                        .into()
                } else {
                    "Moved Scene later among mixed outline siblings · selection kept with this Scene"
                        .into()
                };
                return Ok(());
            }
            let outline_containers = self.ordered_outline_containers()?;
            let parent_index = outline_containers
                .ordered
                .iter()
                .position(|parent| *parent == outline_parent)
                .ok_or("selected Scene parent is missing from the outline")?;
            let ordered_candidates = if direction < 0 {
                outline_containers.ordered[..parent_index]
                    .iter()
                    .rev()
                    .copied()
                    .collect::<Vec<_>>()
            } else {
                outline_containers.ordered[parent_index.saturating_add(1)..].to_vec()
            };
            let mut candidates = Vec::new();
            for parent in ordered_candidates {
                if !self.outline_destination_is_within_scene_subtree(
                    parent,
                    scene,
                    &outline_containers.parents,
                )? {
                    candidates.push(parent);
                }
            }
            let adjacent_parent = candidates.first().copied();
            let Some(destination) = adjacent_parent else {
                self.message = if direction < 0 {
                    "Already at the first valid outline container · no change made".into()
                } else {
                    "Already at the last valid outline container · no change made".into()
                };
                return Ok(());
            };
            let destination_siblings = self.mixed_outline_siblings_at(destination)?;
            let scene_positions = destination_siblings
                .iter()
                .filter_map(|(position, item)| {
                    matches!(item, MixedOutlineSibling::Scene(_)).then_some(*position)
                })
                .collect::<Vec<_>>();
            let position = if direction < 0 {
                scene_positions
                    .last()
                    .map_or(0, |position| position.saturating_add(1))
            } else {
                scene_positions.first().copied().unwrap_or(0)
            };
            self.move_scene_to_outline_destination(scene, destination, position)?;
            self.refresh()?;
            self.reveal_outline_destination(destination)?;
            self.select_scene_in_current_outliner(scene);
            self.message = format!(
                "Moved Scene to position {} in the adjacent outline container · selection kept",
                position + 1
            );
            return Ok(());
        }
        let included = self.app.scene_is_included(scene)?;
        let candidates = self
            .app
            .list_scenes(false)?
            .into_iter()
            .filter(|candidate| {
                self.app
                    .scene_is_included(candidate.scene.id)
                    .unwrap_or(true)
                    == included
            })
            .collect::<Vec<_>>();
        let Some(parent) = record.chapter_id else {
            let unplaced = candidates
                .iter()
                .filter(|candidate| candidate.chapter_id.is_none())
                .collect::<Vec<_>>();
            let current = unplaced
                .iter()
                .position(|candidate| candidate.scene.id == scene)
                .ok_or("selected unplaced scene is missing from its collection")?;
            let destination = if direction < 0 && current > 0 {
                Some((None, current - 1))
            } else if direction > 0 && current + 1 < unplaced.len() {
                Some((None, current + 1))
            } else if direction > 0 {
                structural_nodes_in_outline_order(&self.app.list_structural_nodes()?)?
                    .into_iter()
                    .find(|node| {
                        node.kind == "chapter"
                            || (node.kind == "section"
                                && candidates
                                    .iter()
                                    .any(|candidate| candidate.chapter_id == Some(node.id)))
                    })
                    .map(|node| (Some(node.id), 0))
            } else {
                None
            };
            let Some((destination, position)) = destination else {
                self.message = "Already at the end of Unplaced · no change made".into();
                return Ok(());
            };
            if let Some(parent) = destination {
                self.app.move_scene(scene, parent, position as u32)?;
                self.message = "Moved scene from Unplaced into the first outline container".into();
            } else {
                self.app.reorder_unplaced_scene(scene, position as u32)?;
                self.message = format!(
                    "Moved unplaced scene to position {} · selection kept with this scene",
                    position + 1
                );
            }
            self.refresh()?;
            if self.workspace == Workspace::Outline {
                self.reveal_outline_ancestors(destination)?;
            }
            self.select_scene_in_current_outliner(scene);
            return Ok(());
        };
        let same_parent = candidates
            .iter()
            .filter(|candidate| candidate.chapter_id == Some(parent))
            .collect::<Vec<_>>();
        let current = same_parent
            .iter()
            .position(|candidate| candidate.scene.id == scene)
            .ok_or("selected scene is missing from its outline parent")?;
        let destination = if direction < 0 && current > 0 {
            let target = same_parent[current - 1]
                .position
                .ok_or("target scene has no manuscript position")?;
            Some((Some(parent), target))
        } else if direction > 0 && current + 1 < same_parent.len() {
            let target = same_parent[current + 1]
                .position
                .ok_or("target scene has no manuscript position")?;
            Some((Some(parent), target))
        } else {
            let populated_parents = candidates
                .iter()
                .filter_map(|candidate| candidate.chapter_id)
                .collect::<BTreeSet<_>>();
            let chapters = structural_nodes_in_outline_order(&self.app.list_structural_nodes()?)?
                .into_iter()
                .filter(|node| {
                    node.kind == "chapter"
                        || (node.kind == "section" && populated_parents.contains(&node.id))
                })
                .collect::<Vec<_>>();
            let parent_index = chapters
                .iter()
                .position(|node| node.id == parent)
                .ok_or("scene parent is missing from the outline")?;
            let adjacent = if direction < 0 {
                parent_index
                    .checked_sub(1)
                    .and_then(|index| chapters.get(index))
                    .map(|node| node.id)
            } else {
                chapters.get(parent_index + 1).map(|node| node.id)
            };
            adjacent
                .map(|destination| {
                    let peers = candidates
                        .iter()
                        .filter(|candidate| candidate.chapter_id == Some(destination))
                        .collect::<Vec<_>>();
                    let position = if direction < 0 {
                        peers
                            .last()
                            .and_then(|peer| peer.position)
                            .map_or(0, |position| position.saturating_add(1))
                    } else {
                        peers.first().and_then(|peer| peer.position).unwrap_or(0)
                    };
                    (Some(destination), position)
                })
                .or_else(|| {
                    (direction < 0
                        && parent_index == 0
                        && chapters
                            .iter()
                            .find(|node| node.id == parent)
                            .is_some_and(|node| node.kind == "chapter"))
                    .then_some((None, 0))
                })
        };
        let Some((destination, position)) = destination else {
            self.message = if direction < 0 {
                "Already at the first scene container · no change made".into()
            } else {
                "Already at the last scene container · no change made".into()
            };
            return Ok(());
        };
        if let Some(destination) = destination {
            self.app.move_scene(scene, destination, position)?;
        } else {
            let unplaced_count = self
                .app
                .list_scenes(false)?
                .iter()
                .filter(|candidate| candidate.chapter_id.is_none())
                .count();
            self.app.unplace_scene(scene, unplaced_count as u32)?;
        }
        self.refresh()?;
        if self.workspace == Workspace::Outline {
            self.reveal_outline_ancestors(destination)?;
        }
        self.select_scene_in_current_outliner(scene);
        self.message = format!(
            "Moved scene to position {} in {} · selection kept with this scene",
            position + 1,
            self.app
                .list_structural_nodes()?
                .into_iter()
                .find(|node| Some(node.id) == destination)
                .map_or_else(|| "Unplaced".to_owned(), |node| node.title)
        );
        Ok(())
    }

    pub(super) fn move_selected_card_chapter(
        &mut self,
        direction: isize,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.removed_scenes_list {
            self.message = "Restore the scene before moving its chapter".into();
            return Ok(());
        }
        let selected_scene = selected_scene_for_workspace(self);
        let selected_outline_chapter = if self.workspace == Workspace::Outline {
            match outline_rows(self).get(self.selected) {
                Some(OutlineRow::Chapter { id, .. }) => Some(*id),
                _ => None,
            }
        } else {
            None
        };
        let chapter = self
            .selected_card_chapter
            .map(|(chapter, _)| chapter)
            .or(selected_outline_chapter)
            .or_else(|| selected_scene.and_then(|scene| self.app.get_scene(scene).ok()?.chapter_id))
            .ok_or("select a chapter header or a placed scene to move its chapter block")?;
        let nodes = self.app.list_structural_nodes()?;
        let selected = nodes
            .iter()
            .find(|node| node.id == chapter)
            .ok_or("scene chapter is missing from the outline")?;
        let title = selected.title.clone();
        let moved = self.app.move_outline_selection_one_position(
            &[story_storage::OutlineItemIdentity::Structural(chapter)],
            direction > 0,
        )?;
        if moved == 0 {
            self.message = "Chapter is already at this boundary · no change made".into();
            return Ok(());
        }
        self.refresh()?;
        if let Some(scene) = selected_scene {
            self.select_scene_in_current_outliner(scene);
        } else if self.workspace == Workspace::Cards {
            self.selected_card_chapter = Some((chapter, true));
        } else {
            self.selected = outline_rows(self)
                .iter()
                .position(|row| matches!(row, OutlineRow::Chapter { id, .. } if *id == chapter))
                .unwrap_or(self.selected);
        }
        self.message = format!(
            "Moved chapter “{}” as a block · scene order and identity preserved",
            title
        );
        Ok(())
    }

    pub(super) fn start_chapter_at_selected_card(&mut self) {
        self.mode = Some('H');
        self.prompt.clear();
        self.message = "New chapter at this position · enter a title or Esc to cancel".into();
    }
    pub(super) fn outline_move_destination(
        &self,
        move_down: bool,
    ) -> Option<(story_core::NodeId, Option<story_core::NodeId>, u32)> {
        if self.workspace != Workspace::Outline {
            return None;
        }
        let node_id = match outline_rows(self).get(self.selected)? {
            OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. } => *id,
            _ => return None,
        };
        let nodes = self.app.list_structural_nodes().ok()?;
        let node = nodes.iter().find(|node| node.id == node_id)?;
        let parent_node = node
            .parent_id
            .and_then(|parent| nodes.iter().find(|candidate| candidate.id == parent));
        let ordered = structural_nodes_in_outline_order(&nodes).ok()?;
        let index = ordered
            .iter()
            .position(|candidate| candidate.id == node_id)?;
        let valid_destination = |candidate: &&story_storage::StructuralNodeSummary| {
            let adjacent_container = parent_node.is_some_and(|parent| {
                candidate.parent_id == parent.parent_id && candidate.id != parent.id
            });
            let destination_parent = if adjacent_container {
                Some(candidate.id)
            } else {
                candidate.parent_id
            };
            destination_parent.is_none_or(|parent_id| {
                nodes.iter().any(|parent| {
                    parent.id == parent_id
                        && (parent.kind == "section"
                            || (node.kind == "section" && parent.kind == "chapter"))
                })
            })
        };
        let target = if move_down {
            ordered.iter().skip(index + 1).find(|candidate| {
                !structural_node_is_descendant(candidate.id, node_id, &nodes)
                    && valid_destination(candidate)
                    && (candidate.kind == node.kind
                        || candidate.parent_id == node.parent_id
                        || parent_node.is_some_and(|parent| {
                            candidate.parent_id == parent.parent_id && candidate.id != parent.id
                        }))
            })
        } else {
            ordered[..index].iter().rev().find(|candidate| {
                !structural_node_is_descendant(candidate.id, node_id, &nodes)
                    && valid_destination(candidate)
                    && (candidate.kind == node.kind
                        || candidate.parent_id == node.parent_id
                        || parent_node.is_some_and(|parent| {
                            candidate.parent_id == parent.parent_id && candidate.id != parent.id
                        }))
            })
        };
        let target = target?;
        let adjacent_container = parent_node
            .is_some_and(|parent| target.parent_id == parent.parent_id && target.id != parent.id);
        if adjacent_container {
            let parent = Some(target.id);
            let position = if move_down {
                0
            } else {
                self.app.next_structural_node_position(parent).ok()?
            };
            return Some((node_id, parent, position));
        }
        let position = if move_down || target.parent_id != node.parent_id {
            target.position.saturating_add(u32::from(!move_down))
        } else {
            target.position
        };
        Some((node_id, target.parent_id, position))
    }
    pub(super) fn move_selected_outline_item(
        &mut self,
        move_down: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some((node, parent, position)) = self.outline_move_destination(move_down) else {
            self.message = "No outline item in that direction".into();
            return Ok(());
        };
        self.app
            .move_structural_node_with_history(node, parent, position)?;
        self.refresh()?;
        self.reveal_outline_ancestors(parent)?;
        self.selected = outline_rows(self)
            .iter()
            .position(|row| {
                matches!(row, OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. } if *id == node)
            })
            .unwrap_or(0);
        self.message = if move_down {
            "Outline item moved down".into()
        } else {
            "Outline item moved up".into()
        };
        Ok(())
    }
    pub(super) fn outline_entry_can_move(&self, move_down: bool) -> bool {
        if self.workspace == Workspace::Outline
            && (!self.selected_scenes.is_empty() || !self.selected_structural_nodes.is_empty())
        {
            return true;
        }
        match focused_outline_row(self).as_ref() {
            Some(OutlineRow::Scene(_)) => true,
            Some(OutlineRow::Section { .. } | OutlineRow::Chapter { .. }) => {
                self.mixed_structural_move_destination(move_down).is_some()
                    || self.outline_move_destination(move_down).is_some()
            }
            _ => false,
        }
    }

    pub(super) fn mixed_structural_move_destination(
        &self,
        move_down: bool,
    ) -> Option<(NodeId, Option<NodeId>, u32)> {
        let node_id = match outline_rows(self).get(self.selected)? {
            OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. } => *id,
            _ => return None,
        };
        let nodes = self.app.list_structural_nodes().ok()?;
        let node = nodes.iter().find(|node| node.id == node_id)?;
        let siblings = self.mixed_outline_siblings(node.parent_id).ok()?;
        let current = siblings.iter().position(
            |(_, item)| matches!(item, MixedOutlineSibling::Structural(id) if *id == node_id),
        )?;
        let target_index = if move_down {
            (current + 1 < siblings.len()).then_some(current + 1)
        } else {
            current.checked_sub(1)
        }?;
        Some((node_id, node.parent_id, siblings[target_index].0))
    }

    pub(super) fn move_selected_structural_mixed_sibling(
        &mut self,
        move_down: bool,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        let Some((node, parent, _position)) = self.mixed_structural_move_destination(move_down)
        else {
            return Ok(false);
        };
        let moved = self.app.move_outline_selection_one_position(
            &[story_storage::OutlineItemIdentity::Structural(node)],
            move_down,
        )?;
        if moved == 0 {
            return Ok(false);
        }
        self.refresh()?;
        self.reveal_outline_ancestors(parent)?;
        self.selected = outline_rows(self)
            .iter()
            .position(|row| {
                matches!(row, OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. } if *id == node)
            })
            .unwrap_or(0);
        self.message = if move_down {
            "Moved outline item later among mixed siblings · selection kept with this item".into()
        } else {
            "Moved outline item earlier among mixed siblings · selection kept with this item".into()
        };
        Ok(true)
    }

    pub(super) fn move_selected_outline_entry(
        &mut self,
        move_down: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.workspace == Workspace::Outline
            && (!self.selected_scenes.is_empty() || !self.selected_structural_nodes.is_empty())
        {
            let mut selection = self
                .selected_structural_nodes
                .iter()
                .copied()
                .map(story_storage::OutlineItemIdentity::Structural)
                .collect::<Vec<_>>();
            selection.extend(
                self.selected_scenes
                    .iter()
                    .copied()
                    .map(story_storage::OutlineItemIdentity::Scene),
            );
            let selected_key = focused_outline_row(self)
                .as_ref()
                .map(outline_row_selection_key);
            let moved = self
                .app
                .move_outline_selection_one_position(&selection, move_down)?;
            self.refresh()?;
            self.restore_outliner_selection_key(selected_key.as_deref());
            self.save_session()?;
            self.message = if moved == 0 {
                "Selected outline items are already at that sibling boundary".into()
            } else {
                format!(
                    "Moved {moved} selected outline item(s) {} · selection retained",
                    if move_down { "later" } else { "earlier" }
                )
            };
            return Ok(());
        }
        if self.workspace == Workspace::Cards {
            if self.selected_card_chapter.is_some() {
                return self.move_selected_card_chapter(if move_down { 1 } else { -1 });
            }
            if selected_scene_for_workspace(self).is_some() {
                return self.move_scene_card(if move_down { 1 } else { -1 });
            }
            self.message = "Select a scene or chapter heading to move it".into();
            return Ok(());
        }
        match outline_rows(self).get(self.selected) {
            Some(OutlineRow::Scene(_)) => self.move_scene_card(if move_down { 1 } else { -1 }),
            Some(OutlineRow::Section { .. } | OutlineRow::Chapter { .. }) => {
                if self.move_selected_structural_mixed_sibling(move_down)? {
                    Ok(())
                } else {
                    self.move_selected_outline_item(move_down)
                }
            }
            _ => {
                self.message = "Select a scene, chapter or section to move it".into();
                Ok(())
            }
        }
    }
    pub(super) fn move_selected_outline_depth(
        &mut self,
        demote: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let selected_card = self.selected_card_chapter;
        let id = selected_card.map(|(id, _)| id).or_else(|| {
            match outline_rows(self).get(self.selected) {
                Some(OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. }) => Some(*id),
                _ => None,
            }
        });
        let Some(id) = id else {
            self.message = "Select a chapter or section to change its outline level".into();
            return Ok(());
        };
        let nodes = self.app.list_structural_nodes()?;
        let Some(node) = nodes.iter().find(|node| node.id == id) else {
            self.message = "Selected outline item no longer exists · no change made".into();
            return Ok(());
        };
        let target_parent = if demote {
            let mut sections = nodes
                .iter()
                .filter(|sibling| sibling.parent_id == node.parent_id && sibling.kind == "section")
                .collect::<Vec<_>>();
            sections.sort_by_key(|section| section.position);
            sections
                .into_iter()
                .take_while(|section| section.id != id)
                .last()
                .map(|section| Some(section.id))
        } else {
            node.parent_id.and_then(|parent| {
                nodes
                    .iter()
                    .find(|candidate| candidate.id == parent)
                    .map(|candidate| candidate.parent_id)
            })
        };
        let Some(parent) = target_parent else {
            self.message = if demote {
                "No preceding section can contain this item · no change made".into()
            } else {
                "This item is already at the top outline level · no change made".into()
            };
            return Ok(());
        };
        let position = self.app.next_structural_node_position(parent)?;
        self.app
            .move_structural_node_with_history(id, parent, position)?;
        self.refresh()?;
        if let Some((_, included)) = selected_card {
            self.selected_card_chapter = Some((id, included));
        } else {
            self.selected = outline_rows(self)
                .iter()
                .position(|row| matches!(row, OutlineRow::Section { id: row_id, .. } | OutlineRow::Chapter { id: row_id, .. } if *row_id == id))
                .unwrap_or(0);
        }
        self.message = if demote {
            "Outline item nested under the preceding section".into()
        } else {
            "Outline item promoted one level".into()
        };
        Ok(())
    }
}
