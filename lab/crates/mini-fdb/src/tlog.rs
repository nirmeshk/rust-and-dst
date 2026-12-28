use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use crate::error::TxnError;
use crate::traits::{Sequencer, TransactionLog, WriteSet};
use crate::Version;

/// Simple monotonic in-memory sequencer (already implemented for Milestone 1).
pub struct InMemorySequencer {
    latest: AtomicU64,
}

impl InMemorySequencer {
    pub fn new() -> Self {
        Self {
            latest: AtomicU64::new(0),
        }
    }
}

impl Default for InMemorySequencer {
    fn default() -> Self {
        Self::new()
    }
}

impl Sequencer for InMemorySequencer {
    async fn current_read_version(&self) -> Version {
        Version(self.latest.load(Ordering::SeqCst))
    }

    async fn advance_commit_version(&self) -> Version {
        // fetch_add returns the previous value, so + 1 is the new version.
        Version(self.latest.fetch_add(1, Ordering::SeqCst) + 1)
    }
}

/// Simple in-memory WAL for Milestone 1 (will become a real BlockStorage WAL in Phase 4).
pub struct InMemoryTLog {
    entries: Mutex<Vec<(Version, WriteSet)>>,
}

impl InMemoryTLog {
    pub fn new() -> Self {
        Self {
            entries: Mutex::new(Vec::new()),
        }
    }

    pub fn len(&self) -> usize {
        self.entries.lock().expect("tlog mutex poisoned").len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl Default for InMemoryTLog {
    fn default() -> Self {
        Self::new()
    }
}

impl TransactionLog for InMemoryTLog {
    async fn append(&self, commit_version: Version, writes: &WriteSet) -> Result<(), TxnError> {
        let mut guard = self.entries.lock().expect("tlog mutex poisoned");
        if let Some((last_ver, _)) = guard.last() {
            // TigerStyle invariant: TLog versions must strictly increase.
            assert!(
                commit_version > *last_ver,
                "TLog monotonicity violated: {commit_version:?} <= {last_ver:?}"
            );
        }
        guard.push((commit_version, writes.clone()));
        Ok(())
    }
}
