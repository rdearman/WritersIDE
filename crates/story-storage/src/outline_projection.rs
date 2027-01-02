//! Metadata-only projections of manuscript and structural outline state.

use story_core::{NodeId, SceneId};
use uuid::Uuid;

use super::{
    ContentUnitId, ManuscriptTextDocumentId, ManuscriptTextDocumentSummary, ProjectStore, Result,
    StorageError, StructuralNodeSummary,
};

impl ProjectStore {
    pub fn list_structural_nodes(&self) -> Result<Vec<StructuralNodeSummary>> {
        let mut stmt = self.conn.prepare("SELECT id,parent_id,parent_scene_id,kind,title,synopsis,position,target_words FROM structural_node WHERE archived=0 ORDER BY parent_id,parent_scene_id,position,id")?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, Option<String>>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, String>(5)?,
                row.get::<_, u32>(6)?,
                row.get::<_, Option<u64>>(7)?,
            ))
        })?;
        rows.map(|row| {
            let (id, parent, scene_parent, kind, title, synopsis, position, target_words) = row?;
            let uuid = |value: String| {
                Uuid::parse_str(&value).map_err(|error| {
                    rusqlite::Error::FromSqlConversionFailure(
                        0,
                        rusqlite::types::Type::Text,
                        Box::new(error),
                    )
                })
            };
            Ok(StructuralNodeSummary {
                id: NodeId(uuid(id)?),
                parent_id: parent.map(uuid).transpose()?.map(NodeId),
                parent_scene_id: scene_parent.map(uuid).transpose()?.map(SceneId),
                kind,
                title,
                synopsis,
                position,
                target_words,
                archived: false,
            })
        })
        .collect::<std::result::Result<Vec<_>, rusqlite::Error>>()
        .map_err(StorageError::from)
    }

    /// List active manuscript prose identities and their parent placement
    /// without reading their text files or counting words. The records include
    /// excluded documents so an authoring projection can show the complete
    /// manuscript; publication inclusion remains a separate compile concern.
    pub fn list_manuscript_text_document_summaries(
        &self,
    ) -> Result<Vec<ManuscriptTextDocumentSummary>> {
        let mut statement = self.conn.prepare(
            "SELECT kind,id,title,parent_node_id,parent_scene_id,position FROM (
                SELECT 'content_unit' AS kind,id,title,parent_node_id,NULL AS parent_scene_id,position
                FROM content_unit
                WHERE archived=0 AND kind IN ('section_body','chapter_body')
                UNION ALL
                SELECT 'scene' AS kind,s.id,s.title,p.chapter_id,p.parent_scene_id,p.position
                FROM scene s JOIN scene_placement p ON p.scene_id=s.id
                WHERE s.archived=0
            ) ORDER BY parent_node_id,parent_scene_id,position,kind,id",
        )?;
        let rows = statement.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, Option<String>>(3)?,
                row.get::<_, Option<String>>(4)?,
                row.get::<_, u32>(5)?,
            ))
        })?;
        rows.map(|row| {
            let (kind, id, title, parent, scene_parent, position) = row?;
            let id = Uuid::parse_str(&id).map_err(|error| {
                rusqlite::Error::FromSqlConversionFailure(
                    1,
                    rusqlite::types::Type::Text,
                    Box::new(error),
                )
            })?;
            let parent = parent
                .map(|value| Uuid::parse_str(&value))
                .transpose()
                .map_err(|error| {
                    rusqlite::Error::FromSqlConversionFailure(
                        3,
                        rusqlite::types::Type::Text,
                        Box::new(error),
                    )
                })?;
            let scene_parent = scene_parent
                .map(|value| Uuid::parse_str(&value))
                .transpose()
                .map_err(|error| {
                    rusqlite::Error::FromSqlConversionFailure(
                        4,
                        rusqlite::types::Type::Text,
                        Box::new(error),
                    )
                })?;
            let id = match kind.as_str() {
                "scene" => ManuscriptTextDocumentId::Scene(SceneId(id)),
                "content_unit" => ManuscriptTextDocumentId::ContentUnit(ContentUnitId(id)),
                _ => unreachable!("the query only returns declared manuscript text kinds"),
            };
            Ok(ManuscriptTextDocumentSummary {
                id,
                title,
                parent_node_id: parent.map(NodeId),
                parent_scene_id: scene_parent.map(SceneId),
                position,
            })
        })
        .collect::<std::result::Result<Vec<_>, rusqlite::Error>>()
        .map_err(StorageError::from)
    }
}
