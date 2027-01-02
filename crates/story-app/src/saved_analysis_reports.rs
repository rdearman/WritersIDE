//! Safe persistence and management of author-defined analysis reports.

use super::{AppError, Result, WriterApp, sync_output_directory, write_project_file_atomically};
use std::{
    fs,
    path::{Path, PathBuf},
};

fn analysis_report_directory(project_root: &Path) -> Result<PathBuf> {
    let hidden = project_root.join(".writers-ide");
    let directory = project_root.join(".writers-ide/reports");
    if let Ok(metadata) = fs::symlink_metadata(&hidden)
        && (metadata.file_type().is_symlink() || !metadata.is_dir())
    {
        return Err(AppError::Domain(
            "project metadata directory must be a real directory".into(),
        ));
    }
    if let Ok(metadata) = fs::symlink_metadata(&directory)
        && (metadata.file_type().is_symlink() || !metadata.is_dir())
    {
        return Err(AppError::Domain(
            "saved report directory must be a real project directory".into(),
        ));
    }
    Ok(directory)
}

fn analysis_report_slug(name: &str) -> Result<String> {
    let mut slug = String::new();
    let mut separator = false;
    for character in name.trim().chars() {
        if character.is_ascii_alphanumeric() {
            if separator && !slug.is_empty() {
                slug.push('-');
            }
            slug.push(character.to_ascii_lowercase());
            separator = false;
        } else {
            separator = true;
        }
        if slug.len() > 80 {
            return Err(AppError::Domain("saved report name is too long".into()));
        }
    }
    if slug.is_empty() {
        return Err(AppError::Domain(
            "saved report name must contain an ASCII letter or number".into(),
        ));
    }
    Ok(slug)
}

fn analysis_report_path(project_root: &Path, name: &str) -> Result<PathBuf> {
    Ok(analysis_report_directory(project_root)?
        .join(format!("{}.toml", analysis_report_slug(name)?)))
}

fn validate_saved_report_file(path: &Path) -> Result<()> {
    match fs::symlink_metadata(path) {
        Err(error) => Err(AppError::Domain(format!(
            "inspect saved report {}: {error}",
            path.display()
        ))),
        Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_file() => Err(
            AppError::Domain("saved report must be a regular project file".into()),
        ),
        Ok(_) => Ok(()),
    }
}

impl WriterApp {
    /// Save a named report definition in the project so it travels with the
    /// project directory and can be edited or rerun on another computer.
    pub fn save_analysis_report_definition(
        &self,
        definition: &story_analysis::report_builder::ReportDefinition,
    ) -> Result<PathBuf> {
        let contents = definition
            .to_toml()
            .map_err(|error| AppError::Domain(format!("invalid report definition: {error}")))?;
        let path = analysis_report_path(self.project_root(), &definition.name)?;
        write_project_file_atomically(&path, contents.as_bytes())?;
        Ok(path)
    }
    pub fn load_analysis_report_definition(
        &self,
        name: &str,
    ) -> Result<Option<story_analysis::report_builder::ReportDefinition>> {
        let path = analysis_report_path(self.project_root(), name)?;
        match fs::symlink_metadata(&path) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => {
                return Err(AppError::Domain(format!(
                    "inspect saved report {}: {error}",
                    path.display()
                )));
            }
            Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_file() => {
                return Err(AppError::Domain(
                    "saved report must be a regular project file".into(),
                ));
            }
            Ok(_) => {}
        }
        let contents = fs::read_to_string(&path)
            .map_err(|error| AppError::Domain(format!("read saved report: {error}")))?;
        story_analysis::report_builder::ReportDefinition::from_toml(&contents)
            .map(Some)
            .map_err(|error| AppError::Domain(format!("parse saved report: {error}")))
    }
    pub fn list_analysis_report_definitions(
        &self,
    ) -> Result<Vec<story_analysis::report_builder::ReportDefinition>> {
        let directory = analysis_report_directory(self.project_root())?;
        let entries = match fs::read_dir(&directory) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => {
                return Err(AppError::Domain(format!(
                    "list saved reports {}: {error}",
                    directory.display()
                )));
            }
        };
        let mut reports = Vec::new();
        for entry in entries {
            let entry = entry
                .map_err(|error| AppError::Domain(format!("read saved report entry: {error}")))?;
            let path = entry.path();
            if path.extension().is_none_or(|extension| extension != "toml") {
                continue;
            }
            if entry
                .file_type()
                .map_err(|error| AppError::Domain(format!("inspect saved report: {error}")))?
                .is_symlink()
            {
                return Err(AppError::Domain(
                    "saved report directory contains a symbolic link".into(),
                ));
            }
            let contents = fs::read_to_string(&path)
                .map_err(|error| AppError::Domain(format!("read saved report: {error}")))?;
            reports.push(
                story_analysis::report_builder::ReportDefinition::from_toml(&contents)
                    .map_err(|error| AppError::Domain(format!("parse saved report: {error}")))?,
            );
        }
        reports.sort_by_key(|report| report.name.to_lowercase());
        Ok(reports)
    }
    /// Rename or replace a saved report definition without exposing its path
    /// to the terminal UI. When the name changes, publish the new definition
    /// first and remove the old file only after the replacement is durable.
    /// If cleanup fails, both definitions remain available and the error is
    /// reported rather than losing the saved report.
    pub fn update_analysis_report_definition(
        &self,
        previous_name: &str,
        definition: &story_analysis::report_builder::ReportDefinition,
    ) -> Result<PathBuf> {
        let contents = definition
            .to_toml()
            .map_err(|error| AppError::Domain(format!("invalid report definition: {error}")))?;
        let previous_path = analysis_report_path(self.project_root(), previous_name)?;
        let target_path = analysis_report_path(self.project_root(), &definition.name)?;
        validate_saved_report_file(&previous_path)?;
        if previous_path != target_path {
            match fs::symlink_metadata(&target_path) {
                Ok(_) => {
                    return Err(AppError::Domain(format!(
                        "a saved report named '{}' already exists",
                        definition.name
                    )));
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    return Err(AppError::Domain(format!(
                        "inspect destination report {}: {error}",
                        target_path.display()
                    )));
                }
            }
        }
        write_project_file_atomically(&target_path, contents.as_bytes())?;
        if previous_path != target_path {
            fs::remove_file(&previous_path).map_err(|error| {
                AppError::Domain(format!(
                    "saved report was renamed to {}, but the previous file could not be removed: {error}",
                    target_path.display()
                ))
            })?;
            sync_output_directory(previous_path.parent().expect("report path has a parent"))?;
        }
        Ok(target_path)
    }
    /// Remove one saved report definition after rejecting links and non-file
    /// paths. Callers must obtain author confirmation before invoking this.
    pub fn delete_analysis_report_definition(&self, name: &str) -> Result<()> {
        let path = analysis_report_path(self.project_root(), name)?;
        validate_saved_report_file(&path)?;
        fs::remove_file(&path)
            .map_err(|error| AppError::Domain(format!("delete saved report: {error}")))?;
        sync_output_directory(path.parent().expect("report path has a parent"))?;
        Ok(())
    }
}
