//! Typed story-link persistence and transclusion expansion.

use super::{BrokenLink, ProjectStore, Result, StorageError, TranscludedPassage, now};
use rusqlite::params;
use story_core::{
    AnchorId, CharacterId, EntityRef, LinkId, LinkKind, NodeId, PlotlineId, ReadingId, ResearchId,
    SceneId, StoryLink,
};
use uuid::Uuid;

impl ProjectStore {
    pub fn create_story_link(&mut self, link: &StoryLink) -> Result<()> {
        for endpoint in [link.source, link.target] {
            if let EntityRef::Structural(id) = endpoint {
                let exists: bool = self.conn.query_row(
                    "SELECT EXISTS(SELECT 1 FROM structural_node WHERE id=?1 AND archived=0)",
                    [id.to_string()],
                    |row| row.get(0),
                )?;
                if !exists {
                    return Err(StorageError::NotFound(id.to_string()));
                }
            }
        }
        if matches!(link.kind, LinkKind::Includes | LinkKind::Transcludes)
            && (!matches!(
                link.source,
                EntityRef::Scene(_) | EntityRef::Research(_) | EntityRef::Reading(_)
            ) || !matches!(
                link.target,
                EntityRef::Scene(_) | EntityRef::Research(_) | EntityRef::Reading(_)
            ))
        {
            return Err(StorageError::Invalid(
                "inclusion links require document endpoints".into(),
            ));
        }
        if link.source_anchor.is_some() && !matches!(link.source, EntityRef::Scene(_)) {
            return Err(StorageError::Invalid(
                "passage anchors can only belong to scenes".into(),
            ));
        }
        if link.target_anchor.is_some() && !matches!(link.target, EntityRef::Scene(_)) {
            return Err(StorageError::Invalid(
                "passage anchors can only belong to scenes".into(),
            ));
        }
        self.conn.execute("INSERT INTO story_link(id,source_kind,source_id,source_anchor_id,target_kind,target_id,target_anchor_id,link_kind,label,created_at) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)", params![link.id.to_string(),link.source.kind(),link.source.id(),link.source_anchor.map(|x|x.to_string()),link.target.kind(),link.target.id(),link.target_anchor.map(|x|x.to_string()),link.kind.as_str(),link.label,now()])?;
        Ok(())
    }

    pub fn delete_story_link(&mut self, id: LinkId) -> Result<()> {
        let changed = self
            .conn
            .execute("DELETE FROM story_link WHERE id=?1", [id.to_string()])?;
        if changed == 0 {
            return Err(StorageError::NotFound(id.to_string()));
        }
        Ok(())
    }

    pub fn expand_document_inclusions(&self, root: EntityRef) -> Result<Vec<TranscludedPassage>> {
        fn visit(
            store: &ProjectStore,
            entity: EntityRef,
            depth: usize,
            seen: &mut std::collections::BTreeSet<(String, String)>,
            output: &mut Vec<TranscludedPassage>,
        ) -> Result<()> {
            let key = (entity.kind().to_owned(), entity.id());
            if !seen.insert(key.clone()) {
                return Err(StorageError::Invalid(
                    "transclusion cycle encountered during rendering".into(),
                ));
            }
            let text = match entity {
                EntityRef::Scene(scene) => store.load_text(scene)?.0,
                EntityRef::Research(research) => store.load_research_text(research)?,
                EntityRef::Reading(reading) => store.get_reading_document(reading)?.extracted_text,
                _ => {
                    return Err(StorageError::Invalid(
                        "inclusion target is not a text document".into(),
                    ));
                }
            };
            output.push(TranscludedPassage {
                source: entity,
                text,
                depth,
            });
            let mut q=store.conn.prepare("SELECT target_kind,target_id FROM story_link WHERE source_kind=?1 AND source_id=?2 AND link_kind IN('transcludes','includes') ORDER BY created_at,id")?;
            let targets = q
                .query_map(params![entity.kind(), entity.id()], |r| {
                    Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
                })?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            for (kind, target) in targets {
                let uuid =
                    Uuid::parse_str(&target).map_err(|e| StorageError::Invalid(e.to_string()))?;
                let entity = match kind.as_str() {
                    "scene" => EntityRef::Scene(SceneId(uuid)),
                    "research" => EntityRef::Research(ResearchId(uuid)),
                    "reading" => EntityRef::Reading(ReadingId(uuid)),
                    _ => {
                        return Err(StorageError::Invalid(format!(
                            "unsupported inclusion document kind: {kind}"
                        )));
                    }
                };
                visit(store, entity, depth + 1, seen, output)?;
            }
            seen.remove(&key);
            Ok(())
        }
        let mut result = Vec::new();
        visit(
            self,
            root,
            0,
            &mut std::collections::BTreeSet::new(),
            &mut result,
        )?;
        Ok(result)
    }

    pub fn expand_scene_transclusions(&self, root: SceneId) -> Result<Vec<TranscludedPassage>> {
        self.expand_document_inclusions(EntityRef::Scene(root))
    }

    pub fn backlinks(&self, target: EntityRef) -> Result<Vec<StoryLink>> {
        let mut q = self.conn.prepare("SELECT id,source_kind,source_id,source_anchor_id,target_kind,target_id,target_anchor_id,link_kind,label FROM story_link WHERE target_kind=?1 AND target_id=?2 ORDER BY created_at,id")?;
        let rows = q.query_map(params![target.kind(), target.id()], read_story_link)?;
        rows.collect::<std::result::Result<Vec<_>, _>>()
            .map_err(StorageError::from)
    }

    pub fn outgoing_links(&self, source: EntityRef) -> Result<Vec<StoryLink>> {
        let mut q = self.conn.prepare("SELECT id,source_kind,source_id,source_anchor_id,target_kind,target_id,target_anchor_id,link_kind,label FROM story_link WHERE source_kind=?1 AND source_id=?2 ORDER BY created_at,id")?;
        let rows = q.query_map(params![source.kind(), source.id()], read_story_link)?;
        rows.collect::<std::result::Result<Vec<_>, _>>()
            .map_err(StorageError::from)
    }

    pub fn broken_links(&self) -> Result<Vec<BrokenLink>> {
        let mut q = self.conn.prepare(
            "SELECT l.id,
             CASE WHEN (l.source_kind='scene' AND NOT EXISTS(SELECT 1 FROM scene WHERE id=l.source_id))
                    OR (l.source_kind='character' AND NOT EXISTS(SELECT 1 FROM character WHERE id=l.source_id))
                    OR (l.source_kind='plotline' AND NOT EXISTS(SELECT 1 FROM plotline WHERE id=l.source_id))
                    OR (l.source_kind='research' AND NOT EXISTS(SELECT 1 FROM research_item WHERE id=l.source_id))
                    OR (l.source_kind='reading' AND NOT EXISTS(SELECT 1 FROM reading_document WHERE id=l.source_id)) THEN 'missing source'
                  WHEN (l.target_kind='scene' AND NOT EXISTS(SELECT 1 FROM scene WHERE id=l.target_id))
                    OR (l.target_kind='character' AND NOT EXISTS(SELECT 1 FROM character WHERE id=l.target_id))
                    OR (l.target_kind='plotline' AND NOT EXISTS(SELECT 1 FROM plotline WHERE id=l.target_id))
                    OR (l.target_kind='research' AND NOT EXISTS(SELECT 1 FROM research_item WHERE id=l.target_id))
                    OR (l.target_kind='reading' AND NOT EXISTS(SELECT 1 FROM reading_document WHERE id=l.target_id))
                    OR (l.target_kind='structural' AND NOT EXISTS(SELECT 1 FROM structural_node WHERE id=l.target_id AND archived=0)) THEN 'missing target'
                  ELSE 'missing passage anchor' END
             FROM story_link l
             WHERE (l.source_kind='scene' AND NOT EXISTS(SELECT 1 FROM scene WHERE id=l.source_id))
                OR (l.source_kind='character' AND NOT EXISTS(SELECT 1 FROM character WHERE id=l.source_id))
                OR (l.source_kind='plotline' AND NOT EXISTS(SELECT 1 FROM plotline WHERE id=l.source_id))
                OR (l.source_kind='research' AND NOT EXISTS(SELECT 1 FROM research_item WHERE id=l.source_id))
                OR (l.source_kind='reading' AND NOT EXISTS(SELECT 1 FROM reading_document WHERE id=l.source_id))
                OR (l.target_kind='scene' AND NOT EXISTS(SELECT 1 FROM scene WHERE id=l.target_id))
                OR (l.target_kind='character' AND NOT EXISTS(SELECT 1 FROM character WHERE id=l.target_id))
                OR (l.target_kind='plotline' AND NOT EXISTS(SELECT 1 FROM plotline WHERE id=l.target_id))
                OR (l.target_kind='research' AND NOT EXISTS(SELECT 1 FROM research_item WHERE id=l.target_id))
                OR (l.target_kind='reading' AND NOT EXISTS(SELECT 1 FROM reading_document WHERE id=l.target_id))
                OR (l.target_kind='structural' AND NOT EXISTS(SELECT 1 FROM structural_node WHERE id=l.target_id AND archived=0))
                OR (l.source_anchor_id IS NOT NULL AND NOT EXISTS(SELECT 1 FROM passage_anchor WHERE id=l.source_anchor_id))
                OR (l.target_anchor_id IS NOT NULL AND NOT EXISTS(SELECT 1 FROM passage_anchor WHERE id=l.target_anchor_id))
             ORDER BY l.id",
        )?;
        let rows = q.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
        rows.map(|row| {
            let (id, reason) = row?;
            Ok::<BrokenLink, rusqlite::Error>(BrokenLink {
                link_id: LinkId(Uuid::parse_str(&id).map_err(|e| {
                    rusqlite::Error::FromSqlConversionFailure(
                        0,
                        rusqlite::types::Type::Text,
                        Box::new(e),
                    )
                })?),
                reason,
            })
        })
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(StorageError::from)
    }
}

fn read_story_link(row: &rusqlite::Row<'_>) -> rusqlite::Result<StoryLink> {
    let id: String = row.get(0)?;
    let source_kind: String = row.get(1)?;
    let source_id: String = row.get(2)?;
    let source_anchor: Option<String> = row.get(3)?;
    let target_kind: String = row.get(4)?;
    let target_id: String = row.get(5)?;
    let target_anchor: Option<String> = row.get(6)?;
    let kind: String = row.get(7)?;
    let uuid = |s: String| {
        Uuid::parse_str(&s).map_err(|e| {
            rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(e))
        })
    };
    let entity = |kind: &str, value: String| -> rusqlite::Result<EntityRef> {
        let id = uuid(value)?;
        match kind {
            "scene" => Ok(EntityRef::Scene(SceneId(id))),
            "structural" => Ok(EntityRef::Structural(NodeId(id))),
            "character" => Ok(EntityRef::Character(CharacterId(id))),
            "plotline" => Ok(EntityRef::Plotline(PlotlineId(id))),
            "research" => Ok(EntityRef::Research(ResearchId(id))),
            "reading" => Ok(EntityRef::Reading(ReadingId(id))),
            _ => Err(rusqlite::Error::InvalidQuery),
        }
    };
    let anchor = |value: Option<String>| -> rusqlite::Result<Option<AnchorId>> {
        value.map(|s| uuid(s).map(AnchorId)).transpose()
    };
    let link_kind = match kind.as_str() {
        "related" => LinkKind::Related,
        "cites" => LinkKind::Cites,
        "transcludes" => LinkKind::Transcludes,
        "includes" => LinkKind::Includes,
        "navigates" => LinkKind::Navigates,
        _ => return Err(rusqlite::Error::InvalidQuery),
    };
    Ok(StoryLink {
        id: LinkId(uuid(id)?),
        source: entity(&source_kind, source_id)?,
        source_anchor: anchor(source_anchor)?,
        target: entity(&target_kind, target_id)?,
        target_anchor: anchor(target_anchor)?,
        kind: link_kind,
        label: row.get(8)?,
    })
}
