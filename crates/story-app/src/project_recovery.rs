//! Project backup, recovery, validation and conflict-resolution use cases.

use super::{ProjectStore, Result, WriterApp};
use std::path::Path;
use story_storage::ConflictResolution;

impl WriterApp {
    pub fn validate_project(&self) -> Result<()> {
        Ok(self.store.validate()?)
    }
    pub fn recover_pending_writes(&mut self) -> Result<usize> {
        Ok(self.store.recover_pending_writes()?.len())
    }
    pub fn pending_conflicts(&self) -> Result<u32> {
        Ok(self.store.pending_conflicts()?)
    }
    pub fn list_recovery_conflicts(&self) -> Result<Vec<story_storage::RecoveryConflict>> {
        Ok(self.store.list_recovery_conflicts()?)
    }
    pub fn list_content_unit_recovery_conflicts(
        &self,
    ) -> Result<Vec<story_storage::ContentUnitRecoveryConflict>> {
        Ok(self.store.list_content_unit_recovery_conflicts()?)
    }
    pub fn backup_project(&mut self, destination: impl AsRef<Path>) -> Result<()> {
        Ok(self.store.backup_to(destination)?)
    }
    pub fn backup_project_archive(&mut self, destination: impl AsRef<Path>) -> Result<()> {
        Ok(self.store.backup_archive_to(destination)?)
    }
    pub fn restore_project_archive(
        archive: impl AsRef<Path>,
        destination: impl AsRef<Path>,
    ) -> Result<()> {
        Ok(ProjectStore::restore_archive_to(archive, destination)?)
    }
    pub fn resolve_conflict(&mut self, txid: &str, resolution: ConflictResolution) -> Result<()> {
        Ok(self.store.resolve_write_conflict(txid, resolution)?)
    }
    pub fn resolve_content_unit_conflict(&mut self, txid: &str, use_prepared: bool) -> Result<()> {
        Ok(self
            .store
            .resolve_content_unit_conflict(txid, use_prepared)?)
    }
}
