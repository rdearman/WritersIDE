//! Scene revision snapshots and guarded restore operations.

use super::{
    ProjectStore, Result, SceneId, SnapshotDiffLine, SnapshotId,
    SnapshotRecord, SnapshotRestoreSelection, StorageError, atomic_write, hash_bytes, line_diff,
    now,
};
use rusqlite::{OptionalExtension, params};
use std::{fs, path::Path};
use uuid::Uuid;

impl ProjectStore {
    pub fn create_snapshot(&mut self, scene: SceneId, label: &str) -> Result<SnapshotId> {
        let (text, hash) = self.load_text(scene)?;
        self.write_snapshot(scene, label, &text, &hash)
    }
    pub fn create_snapshot_from_text(
        &mut self,
        scene: SceneId,
        label: &str,
        text: &str,
        expected_hash: &str,
    ) -> Result<SnapshotId> {
        let (_, current_hash) = self.load_text(scene)?;
        if current_hash != expected_hash {
            return Err(StorageError::Conflict(format!(
                "saved scene changed since the editor loaded it: {scene}"
            )));
        }
        self.write_snapshot(scene, label, text, &hash_bytes(text.as_bytes()))
    }
    fn write_snapshot(
        &mut self,
        scene: SceneId,
        label: &str,
        text: &str,
        hash: &str,
    ) -> Result<SnapshotId> {
        let id = SnapshotId::new();
        let relative = format!(".writers-ide/snapshots/{scene}/{id}.md");
        let target = self.safe_path(Path::new(&relative))?;
        fs::create_dir_all(
            target
                .parent()
                .ok_or_else(|| StorageError::Invalid("snapshot has no parent directory".into()))?,
        )?;
        atomic_write(&target, text.as_bytes())?;
        let result=self.conn.execute("INSERT INTO scene_snapshot(id,scene_id,label,relative_path,sha256,byte_length,created_at) VALUES(?1,?2,?3,?4,?5,?6,?7)",params![id.to_string(),scene.to_string(),label,relative,hash,text.len() as i64,now()]);
        if let Err(error) = result {
            let _ = fs::remove_file(target);
            return Err(error.into());
        }
        Ok(id)
    }
    pub fn list_snapshots(&self, scene: SceneId) -> Result<Vec<SnapshotRecord>> {
        let mut q=self.conn.prepare("SELECT id,label,sha256,created_at FROM scene_snapshot WHERE scene_id=?1 ORDER BY created_at DESC,id DESC")?;
        let rows = q.query_map([scene.to_string()], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
            ))
        })?;
        rows.map(|row| {
            let (id, label, sha256, created_at) = row?;
            Ok::<SnapshotRecord, rusqlite::Error>(SnapshotRecord {
                id: SnapshotId(Uuid::parse_str(&id).map_err(|e| {
                    rusqlite::Error::FromSqlConversionFailure(
                        0,
                        rusqlite::types::Type::Text,
                        Box::new(e),
                    )
                })?),
                scene_id: scene,
                label,
                sha256,
                created_at,
            })
        })
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(StorageError::from)
    }
    pub fn load_snapshot(&self, id: SnapshotId) -> Result<(SnapshotRecord, String)> {
        let row:(String,String,String,String,String)=self.conn.query_row("SELECT scene_id,label,relative_path,sha256,created_at FROM scene_snapshot WHERE id=?1",[id.to_string()],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?))).optional()?.ok_or_else(||StorageError::NotFound(id.to_string()))?;
        let scene =
            SceneId(Uuid::parse_str(&row.0).map_err(|e| StorageError::Invalid(e.to_string()))?);
        let text = fs::read_to_string(self.safe_path(Path::new(&row.2))?)?;
        if hash_bytes(text.as_bytes()) != row.3 {
            return Err(StorageError::Conflict(format!(
                "snapshot {id} was modified externally"
            )));
        }
        Ok((
            SnapshotRecord {
                id,
                scene_id: scene,
                label: row.1,
                sha256: row.3,
                created_at: row.4,
            },
            text,
        ))
    }
    pub fn diff_snapshot(
        &self,
        scene: SceneId,
        snapshot: SnapshotId,
    ) -> Result<Vec<SnapshotDiffLine>> {
        let (record, old) = self.load_snapshot(snapshot)?;
        if record.scene_id != scene {
            return Err(StorageError::Invalid(
                "snapshot belongs to a different scene".into(),
            ));
        }
        let (current, _) = self.load_text(scene)?;
        Ok(line_diff(&old, &current))
    }
    pub fn restore_snapshot(
        &mut self,
        scene: SceneId,
        snapshot: SnapshotId,
        expected_hash: &str,
    ) -> Result<String> {
        let (record, text) = self.load_snapshot(snapshot)?;
        if record.scene_id != scene {
            return Err(StorageError::Invalid(
                "snapshot belongs to a different scene".into(),
            ));
        }
        self.create_snapshot(scene, &format!("Before restore: {}", record.label))?;
        self.save_text(scene, Some(expected_hash), &text)
    }
    pub fn restore_snapshot_lines(
        &mut self,
        scene: SceneId,
        snapshot: SnapshotId,
        expected_hash: &str,
        selection: SnapshotRestoreSelection,
    ) -> Result<String> {
        let SnapshotRestoreSelection {
            current_start,
            current_end,
            snapshot_start,
            snapshot_end,
        } = selection;
        let (record, old) = self.load_snapshot(snapshot)?;
        if record.scene_id != scene {
            return Err(StorageError::Invalid(
                "snapshot belongs to a different scene".into(),
            ));
        }
        let (current, hash) = self.load_text(scene)?;
        if hash != expected_hash {
            return Err(StorageError::Conflict(
                "scene changed before selective restore".into(),
            ));
        }
        let current_lines: Vec<&str> = current.split_inclusive('\n').collect();
        let old_lines: Vec<&str> = old.split_inclusive('\n').collect();
        if current_start > current_end
            || current_end > current_lines.len()
            || snapshot_start > snapshot_end
            || snapshot_end > old_lines.len()
        {
            return Err(StorageError::Invalid(
                "snapshot restore line range is out of bounds".into(),
            ));
        }
        let mut merged = String::new();
        for line in &current_lines[..current_start] {
            merged.push_str(line);
        }
        for line in &old_lines[snapshot_start..snapshot_end] {
            merged.push_str(line);
        }
        for line in &current_lines[current_end..] {
            merged.push_str(line);
        }
        self.create_snapshot(
            scene,
            &format!("Before selective restore: {}", record.label),
        )?;
        self.save_text(scene, Some(expected_hash), &merged)
    }
}
