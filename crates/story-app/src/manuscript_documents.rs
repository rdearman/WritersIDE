//! Authoring projections that enumerate prose in manuscript order.

use std::collections::HashMap;

use story_core::{NodeId, SceneId};

use super::{AppError, ManuscriptDocumentIdentity, ManuscriptDocumentReference, Result, WriterApp};

impl WriterApp {
    /// Return the active prose documents in manuscript order for a structural
    /// node or the whole manuscript. This is metadata-only: it neither loads
    /// the source files nor filters documents excluded from publication. A
    /// continuous editor can therefore bind live shared buffers lazily and
    /// keep publication inclusion independent from authoring visibility.
    pub fn list_manuscript_documents(
        &self,
        root: Option<NodeId>,
    ) -> Result<Vec<ManuscriptDocumentReference>> {
        let nodes = self.list_structural_nodes()?;
        if root.is_some_and(|root| !nodes.iter().any(|node| node.id == root)) {
            return Err(AppError::Domain(
                "the selected manuscript container is no longer available".into(),
            ));
        }
        #[derive(Clone, Copy)]
        enum Child {
            Structural(NodeId),
            Scene(SceneId),
        }
        let documents = self.store.list_manuscript_text_document_summaries()?;
        let mut documents_by_parent = HashMap::<story_storage::OutlineParent, Vec<_>>::new();
        let mut scene_documents =
            HashMap::<SceneId, story_storage::ManuscriptTextDocumentSummary>::new();
        for document in documents {
            let parent = match (document.parent_node_id, document.parent_scene_id) {
                (Some(id), None) => story_storage::OutlineParent::Structural(id),
                (None, Some(id)) => story_storage::OutlineParent::Scene(id),
                (None, None) => story_storage::OutlineParent::Book,
                (Some(_), Some(_)) => {
                    return Err(AppError::Domain(
                        "manuscript document has multiple outline parents".into(),
                    ));
                }
            };
            if let story_storage::ManuscriptTextDocumentId::Scene(id) = document.id {
                scene_documents.insert(id, document.clone());
            }
            documents_by_parent
                .entry(parent)
                .or_default()
                .push(document);
        }

        let mut children =
            HashMap::<story_storage::OutlineParent, Vec<(u32, String, Child)>>::new();
        for node in &nodes {
            let parent = match (node.parent_id, node.parent_scene_id) {
                (Some(id), None) => story_storage::OutlineParent::Structural(id),
                (None, Some(id)) => story_storage::OutlineParent::Scene(id),
                (None, None) => story_storage::OutlineParent::Book,
                (Some(_), Some(_)) => {
                    return Err(AppError::Domain("outline item has multiple parents".into()));
                }
            };
            children.entry(parent).or_default().push((
                node.position,
                format!("node:{}", node.id),
                Child::Structural(node.id),
            ));
        }
        for (scene_id, document) in &scene_documents {
            let parent = match (document.parent_node_id, document.parent_scene_id) {
                (Some(id), None) => story_storage::OutlineParent::Structural(id),
                (None, Some(id)) => story_storage::OutlineParent::Scene(id),
                (None, None) => story_storage::OutlineParent::Book,
                (Some(_), Some(_)) => {
                    return Err(AppError::Domain(
                        "Scene has multiple outline parents".into(),
                    ));
                }
            };
            children.entry(parent).or_default().push((
                document.position,
                format!("scene:{scene_id}"),
                Child::Scene(*scene_id),
            ));
        }
        for siblings in children.values_mut() {
            siblings.sort_by(|left, right| (left.0, &left.1).cmp(&(right.0, &right.1)));
        }

        fn append_children(
            parent: story_storage::OutlineParent,
            nodes: &[story_storage::StructuralNodeSummary],
            children: &HashMap<story_storage::OutlineParent, Vec<(u32, String, Child)>>,
            documents_by_parent: &HashMap<
                story_storage::OutlineParent,
                Vec<story_storage::ManuscriptTextDocumentSummary>,
            >,
            scene_documents: &HashMap<SceneId, story_storage::ManuscriptTextDocumentSummary>,
            visited: &mut std::collections::HashSet<story_storage::OutlineParent>,
            output: &mut Vec<ManuscriptDocumentReference>,
        ) {
            if !visited.insert(parent) {
                return;
            }
            if let story_storage::OutlineParent::Structural(id) = parent
                && let Some(node) = nodes.iter().find(|node| node.id == id)
            {
                let mut own_prose = documents_by_parent
                    .get(&parent)
                    .into_iter()
                    .flatten()
                    .filter(|document| {
                        matches!(
                            document.id,
                            story_storage::ManuscriptTextDocumentId::ContentUnit(_)
                        )
                    })
                    .collect::<Vec<_>>();
                own_prose.sort_by_key(|document| (document.position, document.title.as_str()));
                if matches!(node.kind.as_str(), "section" | "chapter") {
                    output.extend(own_prose.into_iter().map(|document| {
                        ManuscriptDocumentReference {
                            identity: match document.id {
                                story_storage::ManuscriptTextDocumentId::ContentUnit(id) => {
                                    ManuscriptDocumentIdentity::ContentUnit(id)
                                }
                                story_storage::ManuscriptTextDocumentId::Scene(_) => unreachable!(),
                            },
                            title: document.title.clone(),
                        }
                    }));
                }
            }
            if let Some(sibling_rows) = children.get(&parent) {
                for (_, _, child) in sibling_rows {
                    match child {
                        Child::Structural(id) => append_children(
                            story_storage::OutlineParent::Structural(*id),
                            nodes,
                            children,
                            documents_by_parent,
                            scene_documents,
                            visited,
                            output,
                        ),
                        Child::Scene(id) => {
                            if !visited.insert(story_storage::OutlineParent::Scene(*id)) {
                                continue;
                            }
                            if let Some(document) = scene_documents.get(id) {
                                output.push(ManuscriptDocumentReference {
                                    identity: ManuscriptDocumentIdentity::Scene(*id),
                                    title: document.title.clone(),
                                });
                            }
                            visited.remove(&story_storage::OutlineParent::Scene(*id));
                            append_children(
                                story_storage::OutlineParent::Scene(*id),
                                nodes,
                                children,
                                documents_by_parent,
                                scene_documents,
                                visited,
                                output,
                            );
                        }
                    }
                }
            }
        }

        let mut output = Vec::new();
        let mut visited = std::collections::HashSet::new();
        let parent = root.map_or(
            story_storage::OutlineParent::Book,
            story_storage::OutlineParent::Structural,
        );
        append_children(
            parent,
            &nodes,
            &children,
            &documents_by_parent,
            &scene_documents,
            &mut visited,
            &mut output,
        );
        Ok(output)
    }
}
