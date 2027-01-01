//! Project-local proofreading configuration and application use cases.

use super::{AppError, Result, WriterApp};
use std::fs;

impl WriterApp {
    pub fn proofreading_config(&self) -> Result<story_analysis::ProofreadingConfig> {
        let path = self
            .store
            .project_root()
            .join(".writers-ide/diagnostics.toml");
        match std::fs::read_to_string(path) {
            Ok(source) => {
                story_analysis::ProofreadingConfig::from_toml(&source).map_err(AppError::Domain)
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                Ok(story_analysis::ProofreadingConfig::default())
            }
            Err(error) => Err(AppError::Domain(format!(
                "read diagnostics config: {error}"
            ))),
        }
    }
    pub fn proofread_text(&self, text: &str) -> Result<Vec<story_analysis::ProofreadingFinding>> {
        story_analysis::proofread_with_config(text, &self.proofreading_config()?)
            .map_err(AppError::Domain)
    }
    pub fn write_default_proofreading_config(&self) -> Result<std::path::PathBuf> {
        self.write_proofreading_config(story_analysis::ProofreadingPreset::Drafting)
    }
    pub fn write_proofreading_config(
        &self,
        preset: story_analysis::ProofreadingPreset,
    ) -> Result<std::path::PathBuf> {
        let path = self
            .store
            .project_root()
            .join(".writers-ide/diagnostics.toml");
        let source = story_analysis::ProofreadingConfig::preset(preset)
            .to_toml()
            .map_err(AppError::Domain)?;
        use std::io::Write;
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(|error| AppError::Domain(format!("create diagnostics config: {error}")))?;
        file.write_all(source.as_bytes())
            .and_then(|()| file.sync_all())
            .map_err(|error| AppError::Domain(format!("write diagnostics config: {error}")))?;
        Ok(path)
    }
    /// Persist validated project proofreading settings by replacing the TOML file atomically.
    pub fn save_proofreading_config(
        &self,
        config: &story_analysis::ProofreadingConfig,
    ) -> Result<std::path::PathBuf> {
        let source = config.to_toml().map_err(AppError::Domain)?;
        let path = self
            .store
            .project_root()
            .join(".writers-ide/diagnostics.toml");
        let parent = path
            .parent()
            .ok_or_else(|| AppError::Domain("invalid diagnostics configuration path".into()))?;
        fs::create_dir_all(parent)
            .map_err(|error| AppError::Domain(format!("create diagnostics directory: {error}")))?;
        let temp = parent.join(format!(".diagnostics-{}.tmp", uuid::Uuid::new_v4()));
        let write_result = (|| -> std::io::Result<()> {
            use std::io::Write;
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&temp)?;
            file.write_all(source.as_bytes())?;
            file.sync_all()?;
            fs::rename(&temp, &path)?;
            fs::File::open(parent)?.sync_all()?;
            Ok(())
        })();
        if let Err(error) = write_result {
            let _ = fs::remove_file(&temp);
            return Err(AppError::Domain(format!(
                "save diagnostics configuration: {error}"
            )));
        }
        Ok(path)
    }
}
