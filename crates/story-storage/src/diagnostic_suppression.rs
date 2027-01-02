//! Persistence and lifecycle validation for proofreading diagnostic suppressions.

use rusqlite::params;

use super::{DiagnosticSuppressionRecord, ProjectStore, Result, StorageError};

impl ProjectStore {
    pub fn create_diagnostic_suppression(
        &self,
        suppression: &DiagnosticSuppressionRecord,
    ) -> Result<()> {
        let valid_scope = match suppression.scope.as_str() {
            "rule" => suppression.scene_id.is_none() && suppression.finding_fingerprint.is_none(),
            "scene" => suppression.scene_id.is_some() && suppression.finding_fingerprint.is_none(),
            "finding" => {
                suppression.scene_id.is_some() && suppression.finding_fingerprint.is_some()
            }
            _ => false,
        };
        if !valid_scope
            || suppression.rule_id.trim().is_empty()
            || suppression.reason.trim().is_empty()
            || suppression.created_unix_ms < 0
            || suppression.last_checked_unix_ms < 0
            || suppression
                .expires_unix_ms
                .is_some_and(|expires| expires <= suppression.created_unix_ms)
            || suppression.status != "active"
        {
            return Err(StorageError::Invalid(
                "diagnostic suppression fields are invalid".into(),
            ));
        }
        self.conn.execute(
            "INSERT INTO diagnostic_suppression(id,rule_id,scope,scene_id,finding_fingerprint,reason,created_unix_ms,expires_unix_ms,triggering_fingerprint,status,last_checked_unix_ms) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
            params![suppression.id, suppression.rule_id, suppression.scope,
                suppression.scene_id, suppression.finding_fingerprint, suppression.reason,
                suppression.created_unix_ms, suppression.expires_unix_ms,
                suppression.triggering_fingerprint, suppression.status,
                suppression.last_checked_unix_ms],
        )?;
        Ok(())
    }

    pub fn list_diagnostic_suppressions(&self) -> Result<Vec<DiagnosticSuppressionRecord>> {
        let mut statement = self.conn.prepare(
            "SELECT id,rule_id,scope,scene_id,finding_fingerprint,reason,created_unix_ms,expires_unix_ms,triggering_fingerprint,status,last_checked_unix_ms FROM diagnostic_suppression ORDER BY created_unix_ms,id",
        )?;
        let rows = statement.query_map([], |row| {
            Ok(DiagnosticSuppressionRecord {
                id: row.get(0)?,
                rule_id: row.get(1)?,
                scope: row.get(2)?,
                scene_id: row.get(3)?,
                finding_fingerprint: row.get(4)?,
                reason: row.get(5)?,
                created_unix_ms: row.get(6)?,
                expires_unix_ms: row.get(7)?,
                triggering_fingerprint: row.get(8)?,
                status: row.get(9)?,
                last_checked_unix_ms: row.get(10)?,
            })
        })?;
        rows.collect::<std::result::Result<Vec<_>, _>>()
            .map_err(StorageError::from)
    }

    pub fn update_diagnostic_suppression_state(
        &self,
        id: &str,
        status: &str,
        checked_unix_ms: i64,
    ) -> Result<()> {
        if !matches!(status, "active" | "stale" | "expired" | "revoked") || checked_unix_ms < 0 {
            return Err(StorageError::Invalid(
                "diagnostic suppression state is invalid".into(),
            ));
        }
        let changed = self.conn.execute(
            "UPDATE diagnostic_suppression SET status=?2,last_checked_unix_ms=?3 WHERE id=?1",
            params![id, status, checked_unix_ms],
        )?;
        if changed == 0 {
            return Err(StorageError::NotFound(format!(
                "diagnostic suppression {id}"
            )));
        }
        Ok(())
    }
}
