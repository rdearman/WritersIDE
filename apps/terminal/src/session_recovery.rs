use super::pane_registry::RecoveryBuffer;
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::Path,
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
