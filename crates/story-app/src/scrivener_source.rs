//! Scrivener-specific source snapshot safety and binder status mapping.

use super::{AppError, Result};
use std::{fs, path::Path};
use story_core::SceneStatus;

pub(crate) fn scrivener_scene_status(
    inventory: &story_import::ScrivenerProjectInventory,
    item: &story_import::ScrivenerBinderItem,
) -> SceneStatus {
    let source_status = item
        .fields
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case("Status"))
        .map(|(_, value)| {
            inventory
                .status_labels
                .get(value.trim())
                .map_or_else(|| value.trim().to_owned(), Clone::clone)
        });
    let explicit = source_status
        .as_deref()
        .filter(|value| !value.trim().is_empty() && !value.eq_ignore_ascii_case("No Status"))
        .map(|value| value.trim().to_ascii_lowercase().replace(['-', '_'], " "));
    match explicit.as_deref() {
        Some("idea") | Some("to do") => return SceneStatus::Idea,
        Some("outline") | Some("outlined") => return SceneStatus::Outlined,
        Some("ready to draft") | Some("ready") => return SceneStatus::ReadyToDraft,
        Some("drafting") | Some("in progress") | Some("draft") => {
            return SceneStatus::Drafting;
        }
        Some("first draft") | Some("draft complete") => return SceneStatus::DraftComplete,
        Some("revising") | Some("revised") | Some("revised draft") => {
            return SceneStatus::Revising;
        }
        Some("complete") | Some("finished") | Some("final") | Some("final draft") => {
            return SceneStatus::Complete;
        }
        Some("archived") => return SceneStatus::Archived,
        _ => {}
    }

    if item
        .content_markdown
        .as_deref()
        .is_some_and(|content| !content.trim().is_empty())
    {
        SceneStatus::Imported
    } else if item
        .synopsis
        .as_deref()
        .is_some_and(|synopsis| !synopsis.trim().is_empty())
    {
        SceneStatus::Outlined
    } else {
        SceneStatus::Idea
    }
}

pub(crate) fn copy_scrivener_source_tree(source: &Path, destination: &Path) -> Result<()> {
    fn copy_tree(source: &Path, destination: &Path) -> Result<()> {
        fs::create_dir(destination).map_err(|error| {
            AppError::Domain(format!("create Scrivener source snapshot: {error}"))
        })?;
        let mut entries = fs::read_dir(source)
            .map_err(|error| AppError::Domain(format!("read Scrivener source: {error}")))?
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(|error| AppError::Domain(format!("read Scrivener source entry: {error}")))?;
        entries.sort_by_key(|entry| entry.file_name());
        for entry in entries {
            let source_path = entry.path();
            let target_path = destination.join(entry.file_name());
            let kind = entry.file_type().map_err(|error| {
                AppError::Domain(format!("inspect Scrivener source entry: {error}"))
            })?;
            if kind.is_symlink() {
                return Err(AppError::Domain(format!(
                    "Scrivener source snapshots do not copy symlinks: {}",
                    source_path.display()
                )));
            }
            if kind.is_dir() {
                copy_tree(&source_path, &target_path)?;
            } else if kind.is_file() {
                fs::copy(&source_path, &target_path).map_err(|error| {
                    AppError::Domain(format!("copy Scrivener source file: {error}"))
                })?;
                fs::File::open(&target_path)
                    .and_then(|file| file.sync_all())
                    .map_err(|error| {
                        AppError::Domain(format!("sync Scrivener source snapshot: {error}"))
                    })?;
            } else {
                return Err(AppError::Domain(format!(
                    "unsupported Scrivener source entry: {}",
                    source_path.display()
                )));
            }
        }
        fs::File::open(destination)
            .and_then(|directory| directory.sync_all())
            .map_err(|error| {
                AppError::Domain(format!("sync Scrivener snapshot directory: {error}"))
            })?;
        Ok(())
    }

    if destination.exists() {
        return Err(AppError::Domain(format!(
            "Scrivener snapshot destination already exists: {}",
            destination.display()
        )));
    }
    let parent = destination
        .parent()
        .ok_or_else(|| AppError::Domain("Scrivener snapshot has no parent directory".into()))?;
    fs::create_dir_all(parent)
        .map_err(|error| AppError::Domain(format!("create import reference directory: {error}")))?;
    if let Err(error) = copy_tree(source, destination) {
        let _ = fs::remove_dir_all(destination);
        return Err(error);
    }
    Ok(())
}
