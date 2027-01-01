//! Continuous editing workspace assembly and source-buffer preparation.
//!
//! Selection order, live source buffers and container-prose placement remain
//! coordinated here; editor rendering and edit history stay in their owners.

use super::*;

impl AppState {
    pub(super) fn open_continuous_outline(
        &mut self,
        root: story_core::NodeId,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        let references = self.app.list_manuscript_documents(Some(root))?;
        let root_title = self
            .app
            .list_structural_nodes()?
            .into_iter()
            .find(|node| node.id == root)
            .map(|node| node.title)
            .unwrap_or_else(|| "Manuscript".into());
        self.open_continuous_documents(Some(root), root_title, references)
    }

    pub(super) fn open_selected_continuous_items(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let selected_structural_nodes = self
            .focused_registered_pane()
            .map(|pane| pane.selected_structural_nodes.clone())
            .unwrap_or_default();
        if self.workspace != Workspace::Outline
            || self.selected_scenes.len() + selected_structural_nodes.len() < 2
        {
            return Err("select at least two Outline items first".into());
        }
        let mut selected_documents = std::collections::HashSet::new();
        for scene in &self.selected_scenes {
            selected_documents.insert(format!("scene:{scene}"));
        }
        for node in selected_structural_nodes {
            for reference in self.app.list_manuscript_documents(Some(node))? {
                selected_documents.insert(manuscript_document_key(&reference.identity));
            }
        }
        let references = self
            .app
            .list_manuscript_documents(None)?
            .into_iter()
            .filter(|reference| {
                selected_documents.contains(&manuscript_document_key(&reference.identity))
            })
            .collect::<Vec<_>>();
        if references.is_empty() {
            return Err("the selected Outline items contain no available prose documents".into());
        }
        let title = format!("Selected Items ({})", references.len());
        self.open_continuous_documents(None, title, references)?;
        Ok(())
    }

    pub(super) fn open_continuous_documents(
        &mut self,
        root: Option<story_core::NodeId>,
        title: String,
        references: Vec<story_app::ManuscriptDocumentReference>,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        if references.is_empty() {
            return Ok(false);
        }
        let sources = references
            .iter()
            .map(|reference| {
                let key = match reference.identity {
                    story_app::ManuscriptDocumentIdentity::Scene(id) => format!("scene:{id}"),
                    story_app::ManuscriptDocumentIdentity::ContentUnit(id) => {
                        format!("content-unit:{id}")
                    }
                };
                pane_registry::ContinuousEditSource {
                    key,
                    title: reference.title.clone(),
                }
            })
            .collect::<Vec<_>>();

        self.ensure_continuous_source_buffers(&sources)?;

        let first = &references[0];
        let first_key = sources[0].key.clone();
        let selected_row = match first.identity {
            story_app::ManuscriptDocumentIdentity::Scene(id) => outline_rows(self)
                .iter()
                .position(|row| *row == OutlineRow::Scene(id)),
            story_app::ManuscriptDocumentIdentity::ContentUnit(id) => outline_rows(self)
                .iter()
                .position(|row| *row == OutlineRow::ContentUnit(id)),
        };
        if let Some(selected_row) = selected_row {
            self.selected = selected_row;
        }
        match first.identity {
            story_app::ManuscriptDocumentIdentity::Scene(id) => self.open_scene(id)?,
            story_app::ManuscriptDocumentIdentity::ContentUnit(id) => self.open_content_unit(id)?,
        }
        // This is a new ordered view context. Do not carry a selection or
        // viewport from the previously focused document into its first source.
        self.cursor = (0, 0);
        self.editor_selection = None;
        self.scroll = 0;
        if let Some(pane) = self.pane_states.get_mut(self.focused_pane_id()) {
            pane.continuous_edit = Some(pane_registry::ContinuousEditPane {
                root,
                sources,
                selection_anchor: None,
                find_matches: Vec::new(),
                find_index: 0,
            });
            pane.cursor = (0, 0);
            pane.editor_selection = None;
            pane.scroll = 0;
            pane.title = title.clone();
            pane.source_key = first_key;
        }
        self.message = format!(
            "{title} · continuous manuscript view · edits stay in their original documents"
        );
        Ok(true)
    }

    pub(super) fn ensure_continuous_source_buffers(
        &mut self,
        sources: &[pane_registry::ContinuousEditSource],
    ) -> Result<(), Box<dyn std::error::Error>> {
        // Load only missing sources: a peer pane or recovered dirty buffer is
        // already authoritative and must not be overwritten.
        for source in sources {
            if self.editor.get_buffer(&source.key).is_some() {
                continue;
            }
            let loaded = if let Some(identity) = source.key.strip_prefix("scene:") {
                let id = SceneId(uuid::Uuid::parse_str(identity)?);
                let (text, hash) = self.app.load_scene_text(id)?;
                Some((manuscript_editor_lines(&text), hash))
            } else if let Some(identity) = source.key.strip_prefix("content-unit:") {
                let id = story_core::ContentUnitId(uuid::Uuid::parse_str(identity)?);
                let (text, hash) = self.app.load_content_unit_text(id)?;
                Some((manuscript_editor_lines(&text), hash))
            } else {
                None
            };
            if let Some((lines, hash)) = loaded {
                self.editor.seed_loaded_buffer(source.key.clone(), lines);
                if let Some(buffer) = self.editor.get_buffer_mut(&source.key) {
                    buffer.saved_hash = hash;
                    buffer.dirty = false;
                    buffer.undo_stack.clear();
                    buffer.redo_stack.clear();
                }
            } else {
                return Err(format!("unsupported continuous-editor source {}", source.key).into());
            }
        }
        Ok(())
    }

    pub(super) fn open_outline_container(
        &mut self,
        node_id: story_core::NodeId,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let nodes = self.app.list_structural_nodes()?;
        let descendants = nodes
            .iter()
            .filter(|candidate| {
                let mut parent = candidate.parent_id;
                while let Some(parent_id) = parent {
                    if parent_id == node_id {
                        return true;
                    }
                    parent = nodes
                        .iter()
                        .find(|item| item.id == parent_id)
                        .and_then(|item| item.parent_id);
                }
                false
            })
            .map(|node| node.id)
            .collect::<BTreeSet<_>>();

        // Opening a container should reveal its first manuscript document.
        // Expand only its descendants so the selected document remains visible
        // when the author returns to the outliner.
        self.collapsed_outline_nodes
            .retain(|collapsed| *collapsed != node_id && !descendants.contains(collapsed));
        if self.open_continuous_outline(node_id)? {
            return Ok(());
        }
        if let Some(body) = self
            .app
            .list_content_units(false)?
            .into_iter()
            .find(|unit| {
                unit.parent_id == Some(node_id)
                    && matches!(
                        (
                            nodes
                                .iter()
                                .find(|node| node.id == node_id)
                                .map(|node| node.kind.as_str()),
                            unit.kind
                        ),
                        (Some("chapter"), story_core::ContentUnitKind::ChapterBody)
                            | (Some("section"), story_core::ContentUnitKind::SectionBody)
                    )
            })
        {
            self.selected = outline_rows(self)
                .iter()
                .position(|row| {
                    matches!(row, OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. } if *id == node_id)
                })
                .unwrap_or(self.selected);
            return self.open_content_unit(body.id);
        }
        let rows = outline_rows(self);
        let node_row = rows.iter().position(|row| {
            matches!(row, OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. } if *id == node_id)
        });
        let target = node_row.and_then(|position| {
            rows.iter()
                .enumerate()
                .skip(position + 1)
                .find_map(|(row_index, row)| {
                    let belongs_to_node = match row {
                        OutlineRow::ContentUnit(id) => self
                            .app
                            .get_content_unit(*id)
                            .ok()
                            .and_then(|unit| unit.parent_id)
                            .is_some_and(|parent| {
                                parent == node_id || descendants.contains(&parent)
                            }),
                        OutlineRow::Scene(id) => self
                            .app
                            .get_scene(*id)
                            .ok()
                            .and_then(|scene| scene.chapter_id)
                            .is_some_and(|chapter| {
                                chapter == node_id || descendants.contains(&chapter)
                            }),
                        OutlineRow::Section { .. } | OutlineRow::Chapter { .. } => false,
                        OutlineRow::Book(_) => false,
                    };
                    belongs_to_node.then_some((row_index, row.clone()))
                })
        });

        if let Some((row_index, row)) = target {
            self.selected = row_index;
            return match row {
                OutlineRow::ContentUnit(id) => self.open_content_unit(id),
                OutlineRow::Scene(id) => self.open_scene(id),
                OutlineRow::Section { .. } | OutlineRow::Chapter { .. } => unreachable!(),
                OutlineRow::Book(_) => unreachable!(),
            };
        }

        let title = nodes
            .iter()
            .find(|node| node.id == node_id)
            .map(|node| node.title.clone())
            .unwrap_or_else(|| "Selected section".into());
        let kind = nodes
            .iter()
            .find(|node| node.id == node_id)
            .map(|node| {
                if node.kind == "chapter" {
                    story_core::ContentUnitKind::ChapterBody
                } else {
                    story_core::ContentUnitKind::SectionBody
                }
            })
            .ok_or("selected outline item no longer exists")?;
        let body = self.app.create_content_unit(
            kind,
            &format!("{title} prose"),
            Some(node_id),
            0,
            None,
        )?;
        self.refresh()?;
        self.open_content_unit(body)
    }
}
