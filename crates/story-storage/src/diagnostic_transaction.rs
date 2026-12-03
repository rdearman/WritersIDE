//! Metadata-only transaction tracing; SQL and parameter values are never emitted.
use rusqlite::{Connection, Transaction, TransactionBehavior};
use std::ops::Deref;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

static NEXT_TRANSACTION: AtomicU64 = AtomicU64::new(1);

pub(crate) struct ObservedTransaction<'connection> {
    transaction: Option<Transaction<'connection>>,
    id: u64,
    started: Option<Instant>,
}

impl<'connection> ObservedTransaction<'connection> {
    pub(crate) fn begin(
        connection: &'connection mut Connection,
        behavior: TransactionBehavior,
    ) -> rusqlite::Result<Self> {
        let enabled = tracing::enabled!(target: "wide::diagnostics::storage", tracing::Level::INFO);
        let id = if enabled {
            NEXT_TRANSACTION.fetch_add(1, Ordering::Relaxed)
        } else {
            0
        };
        let started = enabled.then(Instant::now);
        tracing::info!(target: "wide::diagnostics::storage", event = "database_transaction_entry", transaction_id = id);
        let result = connection.transaction_with_behavior(behavior);
        if let Err(error) = &result {
            outcome("database_transaction_begin_failed", id, started, Err(error));
        }
        result.map(|transaction| Self {
            transaction: Some(transaction),
            id,
            started,
        })
    }

    pub(crate) fn commit(mut self) -> rusqlite::Result<()> {
        tracing::info!(target: "wide::diagnostics::storage", event = "database_commit_entry", transaction_id = self.id);
        let result = self.transaction.take().expect("live transaction").commit();
        outcome(
            "database_commit_completed",
            self.id,
            self.started,
            result.as_ref().map(|_| ()),
        );
        result
    }

    pub(crate) fn rollback(mut self) -> rusqlite::Result<()> {
        let result = self
            .transaction
            .take()
            .expect("live transaction")
            .rollback();
        outcome(
            "database_rollback_completed",
            self.id,
            self.started,
            result.as_ref().map(|_| ()),
        );
        result
    }
}

impl<'connection> Deref for ObservedTransaction<'connection> {
    type Target = Transaction<'connection>;
    fn deref(&self) -> &Self::Target {
        self.transaction.as_ref().expect("live transaction")
    }
}

impl Drop for ObservedTransaction<'_> {
    fn drop(&mut self) {
        if let Some(transaction) = self.transaction.take() {
            let result = transaction.rollback();
            outcome(
                "database_rollback_completed",
                self.id,
                self.started,
                result.as_ref().map(|_| ()),
            );
        }
    }
}

fn outcome(
    event: &'static str,
    id: u64,
    started: Option<Instant>,
    result: Result<(), &rusqlite::Error>,
) {
    let code = match result {
        Err(rusqlite::Error::SqliteFailure(code, _)) => code.extended_code,
        _ => 0,
    };
    let elapsed = started.map_or(0, |started| {
        started.elapsed().as_micros().min(u64::MAX as u128) as u64
    });
    tracing::info!(target: "wide::diagnostics::storage",
        event, transaction_id = id, outcome = if result.is_ok() { "ok" } else { "error" },
        sqlite_extended_code = code as i64, duration_us = elapsed,
    );
}
