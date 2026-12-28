use std::collections::BTreeMap;
use std::sync::Mutex;

use bytes::Bytes;

use crate::error::TxnError;
use crate::traits::{ReadSet, Resolver, WriteSet};
use crate::Version;

/// KATA 1: Implement Optimistic Concurrency Control (OCC) conflict detection.
///
/// Tracks the latest `commit_version` for each modified key, plus a bounded
/// history window (`max_history_versions`).
pub struct InMemoryResolver {
    state: Mutex<ResolverState>,
    max_history_versions: u64,
}

#[derive(Default)]
struct ResolverState {
    /// Highest commit version accepted so far.
    last_commit_version: Version,
    /// Map from key -> most recent commit version that wrote/deleted that key.
    last_modified: BTreeMap<Bytes, Version>,
}

impl InMemoryResolver {
    pub fn new(max_history_versions: u64) -> Self {
        assert!(max_history_versions > 0, "history window must be positive");
        Self {
            state: Mutex::new(ResolverState::default()),
            max_history_versions,
        }
    }
}

impl Resolver for InMemoryResolver {
    #[allow(unused_variables)]
    async fn resolve(
        &self,
        read_version: Version,
        commit_version: Version,
        read_set: &ReadSet,
        write_set: &WriteSet,
    ) -> Result<(), TxnError> {
        // TODO (Kata 1):
        // 1. Lock `self.state`.
        // 2. Assert TigerStyle invariant: `commit_version > state.last_commit_version`.
        // 3. Enforce bounded history window:
        //    Let `min_supported = Version(state.last_commit_version.0.saturating_sub(self.max_history_versions))`.
        //    If `read_version < min_supported`, return `Err(TxnError::TransactionTooOld { read_version, min_supported })`.
        // 4. Check every `key` in `read_set`:
        //    If `state.last_modified.get(key)` has a `ver > read_version`,
        //    return `Err(TxnError::Conflict { read_version, conflicting_version: *ver })`.
        // 5. No conflicts! Update `state.last_commit_version = commit_version`,
        //    and for every key in `write_set.keys()`, record `commit_version` in `state.last_modified`.
        // 6. Return `Ok(())`.
        todo!("Kata 1: implement InMemoryResolver::resolve")
    }
}
