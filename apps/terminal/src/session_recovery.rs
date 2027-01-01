use super::pane_registry::RecoveryBuffer;
use crate::{AppState, ensure_project_managed_directory, manuscript_storage_text};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Deserialize)]
struct RecoverySession {
    #[serde(default, alias = "scratch_recovery")]
    buffer_recovery: Vec<RecoveryBuffer>,
}

#[derive(Serialize)]
struct RecoveryIndexEntry<'a> {
    file: String,
    source_identity: &'a str,
}

pub(super) fn extract(
    session: &Path,
    destination: &Path,
) -> Result<usize, Box<dyn std::error::Error>> {
    let bytes = fs::read(session)?;
    let saved: RecoverySession = serde_json::from_slice(&bytes)?;
    if saved.buffer_recovery.is_empty() {
        return Err("The session contains no recoverable buffers; no output was created".into());
    }
    if saved
        .buffer_recovery
        .iter()
        .any(|buffer| !buffer.has_lines())
    {
        return Err("The session contains a buffer with no lines; no output was created".into());
    }
    let parent = destination
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
        .canonicalize()?;
    let destination = parent.join(
        destination
            .file_name()
            .ok_or("Choose a new recovery directory name")?,
    );
    let session_path = session.canonicalize()?;
    if let Some(project) = session_path
        .parent()
        .filter(|path| path.file_name().is_some_and(|name| name == ".writers-ide"))
        .and_then(Path::parent)
        && parent.starts_with(project)
    {
        return Err("Choose a new recovery directory outside the project folder".into());
    }
    fs::create_dir(&destination)?;
    let write_result = (|| -> Result<(), Box<dyn std::error::Error>> {
        let mut index = Vec::new();
        for (number, buffer) in saved.buffer_recovery.iter().enumerate() {
            let filename = format!("recovered-{:03}.txt", number + 1);
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(destination.join(&filename))?;
            file.write_all(buffer.lines().join("\n").as_bytes())?;
            file.sync_all()?;
            index.push(RecoveryIndexEntry {
                file: filename,
                source_identity: buffer.id(),
            });
        }
        let mut index_file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(destination.join("recovery-index.json"))?;
        index_file.write_all(&serde_json::to_vec_pretty(&index)?)?;
        index_file.sync_all()?;
        fs::File::open(&destination)?.sync_all()?;
        fs::File::open(&parent)?.sync_all()?;
        Ok(())
    })();
    if let Err(error) = write_result {
        return Err(format!(
            "Recovery extraction failed; partial files may remain in {}: {error}",
            destination.display()
        )
        .into());
    }
    Ok(saved.buffer_recovery.len())
}

impl AppState {
    pub(super) fn write_recovery_text(
        &self,
        text: &str,
    ) -> Result<PathBuf, Box<dyn std::error::Error>> {
        let project_root = self.app.project_root().canonicalize()?;
        let metadata = project_root.join(".writers-ide");
        ensure_project_managed_directory(&project_root, &metadata)?;
        let recovery = metadata.join("recovery");
        ensure_project_managed_directory(&project_root, &recovery)?;
        let (focused_scene, focused_content_unit) = self.focused_manuscript_document_ids();
        let source_id = focused_scene
            .map(|id| format!("scene-{id}"))
            .or_else(|| focused_content_unit.map(|id| format!("document-{id}")))
            .unwrap_or_else(|| "buffer".into());
        let destination =
            recovery.join(format!("{source_id}-recovery-{}.md", uuid::Uuid::new_v4()));
        let mut temporary = tempfile::NamedTempFile::new_in(&recovery)?;
        use std::io::Write;
        temporary.write_all(text.as_bytes())?;
        temporary.as_file().sync_all()?;
        temporary.persist_noclobber(&destination)?;
        fs::File::open(&recovery)?.sync_all()?;
        Ok(destination)
    }
    pub(super) fn keep_conflicted_memory_version(
        &mut self,
    ) -> Result<PathBuf, Box<dyn std::error::Error>> {
        let (focused_scene, focused_content_unit) = self.focused_manuscript_document_ids();
        let buffer_id = focused_scene
            .map(|id| format!("scene:{id}"))
            .or_else(|| focused_content_unit.map(|id| format!("content-unit:{id}")))
            .ok_or("Keep My Changes requires one scene or chapter document")?;
        let memory_text = self
            .editor
            .get_buffer(&buffer_id)
            .ok_or("conflicted manuscript buffer is not loaded")?
            .join("\n");
        let memory_text =
            manuscript_storage_text(&memory_text, &self.editor_preferences.line_ending);
        let (disk_text, observed_hash, project_hash, scene) = if let Some(scene) = focused_scene {
            let (text, hash) = self.app.read_external_scene_text(scene)?;
            let project_hash = self.app.get_scene(scene)?.content_hash;
            (text, hash, project_hash, Some(scene))
        } else if let Some(unit) = focused_content_unit {
            let (text, hash) = self.app.read_external_content_unit_text(unit)?;
            let project_hash = self.app.get_content_unit(unit)?.content_hash;
            (text, hash, project_hash, None)
        } else {
            return Err("Keep My Changes requires one scene or chapter document".into());
        };
        let recovery = self.write_recovery_text(&disk_text)?;
        let (_, disk_hash) = if let Some(scene) = scene {
            self.app
                .accept_external_scene_text(scene, &project_hash, &observed_hash)?
        } else if let Some(unit) = focused_content_unit {
            self.app
                .accept_external_content_unit_text(unit, &project_hash, &observed_hash)?
        } else {
            unreachable!()
        };
        let new_hash = if let Some(scene) = scene {
            self.app
                .save_scene_text(scene, Some(&disk_hash), &memory_text)?
        } else if let Some(unit) = focused_content_unit {
            self.app
                .save_content_unit_text(unit, Some(&disk_hash), &memory_text)?
        } else {
            unreachable!()
        };
        self.editor.mark_saved(&buffer_id, new_hash);
        let buffer = self
            .editor
            .get_buffer_mut(&buffer_id)
            .ok_or("conflicted manuscript buffer was unloaded during save")?;
        buffer.undo_stack.clear();
        buffer.redo_stack.clear();
        Ok(recovery)
    }
    pub(super) fn save_conflict_context(&self) -> String {
        let project = self
            .app
            .project_root()
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("current project");
        let (focused_scene, focused_content_unit) = self.focused_manuscript_document_ids();
        let (document, path) = if let Some(scene) = focused_scene {
            (
                self.app
                    .get_scene(scene)
                    .map(|record| record.scene.title)
                    .unwrap_or_else(|_| scene.to_string()),
                Some(
                    self.app
                        .project_root()
                        .join("manuscript")
                        .join(format!("{scene}.md")),
                ),
            )
        } else if let Some(unit) = focused_content_unit {
            (
                self.app
                    .get_content_unit(unit)
                    .map(|record| record.title)
                    .unwrap_or_else(|_| unit.to_string()),
                Some(
                    self.app
                        .project_root()
                        .join("manuscript")
                        .join(format!("{unit}.md")),
                ),
            )
        } else {
            ("No document selected".to_owned(), None)
        };
        let modified = path
            .as_ref()
            .and_then(|path| fs::metadata(path).ok())
            .and_then(|metadata| metadata.modified().ok())
            .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|time| format!("{} (Unix seconds)", time.as_secs()))
            .unwrap_or_else(|| "unavailable".to_owned());
        format!(
            "Project: {project} · Document: {document} · On-disk modified: {modified} · In-memory edits: {}",
            if self.focused_pane_buffer_is_dirty() {
                "unsaved"
            } else {
                "saved"
            }
        )
    }
}
