//! Manuscript assembly definitions, review drafts, and validated persistence.

use super::{
    AssemblyDraft, AssemblyDraftItem, AssemblyItemRecord, AssemblySummary, ObservedTransaction,
    ProjectStore, Result, StorageError, compact_assembly_positions, hash_bytes, now,
    query_assembly_item_ids, sync_dir, write_synced,
};
use rusqlite::{TransactionBehavior, params};
use std::{
    fs,
    path::{Path, PathBuf},
};
use story_core::{AssemblyDraftId, AssemblyId, AssemblyItemId, ContentUnitId, SceneId};
use uuid::Uuid;

impl ProjectStore {
    pub fn create_assembly(&mut self, title: &str) -> Result<AssemblyId> {
        if title.trim().is_empty() {
            return Err(StorageError::Invalid(
                "assembly title cannot be empty".into(),
            ));
        }
        let id = AssemblyId::new();
        let timestamp = now();
        self.conn.execute(
            "INSERT INTO manuscript_assembly(id,title,created_at,updated_at) VALUES(?1,?2,?3,?3)",
            params![id.to_string(), title.trim(), timestamp],
        )?;
        Ok(id)
    }

    fn assembly_draft_path(&self, id: AssemblyDraftId) -> Result<PathBuf> {
        self.safe_path(
            &Path::new(".writers-ide")
                .join("assembly-drafts")
                .join(format!("{id}.json")),
        )
    }

    fn persist_assembly_draft(&self, draft: &AssemblyDraft) -> Result<()> {
        let target = self.assembly_draft_path(draft.id)?;
        fs::create_dir_all(target.parent().unwrap())?;
        let temp = target.with_extension(format!("{}.tmp", Uuid::new_v4()));
        write_synced(
            &temp,
            &serde_json::to_vec(draft).map_err(|e| StorageError::Invalid(e.to_string()))?,
        )?;
        fs::rename(&temp, &target)?;
        sync_dir(target.parent().unwrap())?;
        Ok(())
    }

    pub fn create_assembly_draft(&mut self, assembly: AssemblyId) -> Result<AssemblyDraft> {
        let project_id = self.get_project()?.id;
        let mut items = Vec::new();
        for item in self.list_assembly_items(assembly)? {
            if let Some(scene_id) = item.scene_id {
                let (text, expected_hash) = self.load_text(scene_id)?;
                items.push(AssemblyDraftItem {
                    scene_id,
                    expected_hash,
                    text,
                });
            }
        }
        if items.is_empty() {
            return Err(StorageError::Invalid(
                "assembly has no scene items to edit".into(),
            ));
        }
        let draft = AssemblyDraft {
            id: AssemblyDraftId::new(),
            assembly_id: assembly,
            project_id,
            created_at: now(),
            items,
        };
        self.persist_assembly_draft(&draft)?;
        Ok(draft)
    }

    pub fn load_assembly_draft(&self, id: AssemblyDraftId) -> Result<AssemblyDraft> {
        let path = self.assembly_draft_path(id)?;
        let bytes = fs::read(path)?;
        let draft: AssemblyDraft = serde_json::from_slice(&bytes)
            .map_err(|e| StorageError::Invalid(format!("invalid assembly draft {id}: {e}")))?;
        if draft.id != id || draft.project_id != self.get_project()?.id {
            return Err(StorageError::Config(
                "assembly draft identity does not match this project".into(),
            ));
        }
        Ok(draft)
    }

    pub fn list_assembly_drafts(&self) -> Result<Vec<AssemblyDraft>> {
        let dir = self.safe_path(&Path::new(".writers-ide").join("assembly-drafts"))?;
        let mut drafts = Vec::new();
        if !dir.exists() {
            return Ok(drafts);
        }
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            if entry.path().extension().is_some_and(|ext| ext == "json") {
                let id = AssemblyDraftId(
                    Uuid::parse_str(
                        entry
                            .path()
                            .file_stem()
                            .and_then(|s| s.to_str())
                            .unwrap_or_default(),
                    )
                    .map_err(|e| {
                        StorageError::Invalid(format!("invalid assembly draft filename: {e}"))
                    })?,
                );
                drafts.push(self.load_assembly_draft(id)?);
            }
        }
        drafts.sort_by(|a, b| a.created_at.cmp(&b.created_at).then(a.id.cmp(&b.id)));
        Ok(drafts)
    }

    pub fn update_assembly_draft_item(
        &mut self,
        draft_id: AssemblyDraftId,
        scene: SceneId,
        text: &str,
    ) -> Result<()> {
        let mut draft = self.load_assembly_draft(draft_id)?;
        let item = draft
            .items
            .iter_mut()
            .find(|item| item.scene_id == scene)
            .ok_or_else(|| {
                StorageError::NotFound(format!("scene {scene} is not in assembly draft"))
            })?;
        item.text = text.to_owned();
        self.persist_assembly_draft(&draft)
    }

    pub fn replace_assembly_draft_items(
        &mut self,
        id: AssemblyDraftId,
        replacements: &[(SceneId, String)],
    ) -> Result<()> {
        let mut draft = self.load_assembly_draft(id)?;
        Self::replace_assembly_items(&mut draft, replacements)?;
        self.persist_assembly_draft(&draft)
    }

    fn replace_assembly_items(
        draft: &mut AssemblyDraft,
        replacements: &[(SceneId, String)],
    ) -> Result<()> {
        if replacements.len() != draft.items.len() {
            return Err(StorageError::Invalid(
                "assembly draft replacement must include every scene exactly once".into(),
            ));
        }
        let mut seen = std::collections::HashSet::new();
        for (scene, text) in replacements {
            if !seen.insert(*scene) {
                return Err(StorageError::Invalid(
                    "assembly draft contains a duplicate scene".into(),
                ));
            }
            let item = draft
                .items
                .iter_mut()
                .find(|item| item.scene_id == *scene)
                .ok_or_else(|| {
                    StorageError::Invalid(format!("scene {scene} is not in the assembly draft"))
                })?;
            item.text = text.clone();
        }
        Ok(())
    }

    pub fn validate_assembly_draft_items(
        &self,
        id: AssemblyDraftId,
        replacements: &[(SceneId, String)],
    ) -> Result<()> {
        let mut draft = self.load_assembly_draft(id)?;
        Self::replace_assembly_items(&mut draft, replacements)?;
        self.assembly_draft_current_hashes(&draft)?;
        Ok(())
    }

    pub fn commit_assembly_draft(&mut self, id: AssemblyDraftId) -> Result<()> {
        self.commit_assembly_draft_impl(id, false)
    }

    pub fn save_assembly_draft(&mut self, id: AssemblyDraftId) -> Result<()> {
        self.commit_assembly_draft_impl(id, true)
    }

    fn commit_assembly_draft_impl(&mut self, id: AssemblyDraftId, retain: bool) -> Result<()> {
        let mut draft = self.load_assembly_draft(id)?;
        let current = self.assembly_draft_current_hashes(&draft)?;
        for (item, (hash, proposed)) in draft.items.iter().zip(current) {
            if hash != proposed {
                self.save_text(item.scene_id, Some(&hash), &item.text)?;
            }
        }
        if retain {
            for item in &mut draft.items {
                item.expected_hash = hash_bytes(item.text.as_bytes());
            }
            self.persist_assembly_draft(&draft)?;
        } else {
            let path = self.assembly_draft_path(id)?;
            fs::remove_file(&path)?;
            sync_dir(path.parent().unwrap())?;
        }
        Ok(())
    }

    fn assembly_draft_current_hashes(
        &self,
        draft: &AssemblyDraft,
    ) -> Result<Vec<(String, String)>> {
        let mut current = Vec::with_capacity(draft.items.len());
        for item in &draft.items {
            let (_, hash) = self.load_text(item.scene_id)?;
            let proposed = hash_bytes(item.text.as_bytes());
            if hash != item.expected_hash && hash != proposed {
                return Err(StorageError::Conflict(format!(
                    "scene {} changed outside this assembly draft; draft preserved",
                    item.scene_id
                )));
            }
            current.push((hash, proposed));
        }
        Ok(current)
    }

    pub fn list_assemblies(&self) -> Result<Vec<AssemblySummary>> {
        let mut query = self
            .conn
            .prepare("SELECT id,title FROM manuscript_assembly ORDER BY title COLLATE NOCASE,id")?;
        let rows = query.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        rows.map(|row| {
            let (id, title) = row?;
            Ok::<AssemblySummary, rusqlite::Error>(AssemblySummary {
                id: AssemblyId(Uuid::parse_str(&id).map_err(|error| {
                    rusqlite::Error::FromSqlConversionFailure(
                        0,
                        rusqlite::types::Type::Text,
                        Box::new(error),
                    )
                })?),
                title,
            })
        })
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(StorageError::from)
    }

    pub fn list_assembly_items(&self, assembly: AssemblyId) -> Result<Vec<AssemblyItemRecord>> {
        let mut query = self.conn.prepare(
            "SELECT id,position,scene_id,content_unit_id,included FROM assembly_item WHERE assembly_id=?1 ORDER BY position,id",
        )?;
        let rows = query.query_map([assembly.to_string()], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, u32>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, Option<String>>(3)?,
                row.get::<_, bool>(4)?,
            ))
        })?;
        rows.map(|row| {
            let (id, position, scene, content, included) = row?;
            let parse_id = |value: String| {
                Uuid::parse_str(&value).map_err(|error| {
                    rusqlite::Error::FromSqlConversionFailure(
                        0,
                        rusqlite::types::Type::Text,
                        Box::new(error),
                    )
                })
            };
            Ok(AssemblyItemRecord {
                id: AssemblyItemId(parse_id(id)?),
                assembly_id: assembly,
                position,
                scene_id: scene.map(parse_id).transpose()?.map(SceneId),
                content_unit_id: content.map(parse_id).transpose()?.map(ContentUnitId),
                included,
            })
        })
        .collect::<std::result::Result<Vec<_>, rusqlite::Error>>()
        .map_err(StorageError::from)
    }

    pub fn add_assembly_scene(
        &mut self,
        assembly: AssemblyId,
        scene: SceneId,
        position: u32,
    ) -> Result<AssemblyItemId> {
        self.add_assembly_item(assembly, Some(scene), None, position)
    }

    pub fn add_assembly_content_unit(
        &mut self,
        assembly: AssemblyId,
        content: ContentUnitId,
        position: u32,
    ) -> Result<AssemblyItemId> {
        self.add_assembly_item(assembly, None, Some(content), position)
    }

    fn add_assembly_item(
        &mut self,
        assembly: AssemblyId,
        scene: Option<SceneId>,
        content: Option<ContentUnitId>,
        position: u32,
    ) -> Result<AssemblyItemId> {
        if scene.is_some() == content.is_some() {
            return Err(StorageError::Invalid(
                "assembly item must identify exactly one content entity".into(),
            ));
        }
        let id = AssemblyItemId::new();
        let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        let count: u32 = tx.query_row(
            "SELECT count(*) FROM assembly_item WHERE assembly_id=?1",
            [assembly.to_string()],
            |row| row.get(0),
        )?;
        if position > count {
            return Err(StorageError::Invalid(
                "assembly position beyond item count".into(),
            ));
        }
        let max: i64 = tx.query_row(
            "SELECT COALESCE(MAX(position),0) FROM assembly_item WHERE assembly_id=?1",
            [assembly.to_string()],
            |row| row.get(0),
        )?;
        let temporary = max
            .checked_mul(3)
            .and_then(|value| value.checked_add(100))
            .ok_or_else(|| StorageError::Invalid("assembly positions exhausted".into()))?;
        tx.execute(
            "INSERT INTO assembly_item(id,assembly_id,position,scene_id,content_unit_id) VALUES(?1,?2,?3,?4,?5)",
            params![id.to_string(), assembly.to_string(), temporary, scene.map(|value| value.to_string()), content.map(|value| value.to_string())],
        )?;
        let mut ids = query_assembly_item_ids(&tx, assembly)?;
        let inserted = ids
            .iter()
            .position(|value| value == &id.to_string())
            .unwrap();
        let item = ids.remove(inserted);
        ids.insert(position as usize, item);
        compact_assembly_positions(&tx, assembly, &ids)?;
        tx.commit()?;
        Ok(id)
    }

    pub fn move_assembly_item(
        &mut self,
        assembly: AssemblyId,
        item: AssemblyItemId,
        position: u32,
    ) -> Result<()> {
        let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        let mut ids = query_assembly_item_ids(&tx, assembly)?;
        let existing = ids
            .iter()
            .position(|value| value == &item.to_string())
            .ok_or_else(|| StorageError::NotFound(item.to_string()))?;
        let item_id = ids.remove(existing);
        if position as usize > ids.len() {
            return Err(StorageError::Invalid(
                "assembly position beyond item count".into(),
            ));
        }
        ids.insert(position as usize, item_id);
        compact_assembly_positions(&tx, assembly, &ids)?;
        tx.commit()?;
        Ok(())
    }

    pub fn set_assembly_item_included(
        &mut self,
        item: AssemblyItemId,
        included: bool,
    ) -> Result<()> {
        let changed = self.conn.execute(
            "UPDATE assembly_item SET included=?2 WHERE id=?1",
            params![item.to_string(), included],
        )?;
        if changed == 0 {
            return Err(StorageError::NotFound(item.to_string()));
        }
        Ok(())
    }
}
