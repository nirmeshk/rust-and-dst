use std::collections::BTreeMap;
use std::sync::RwLock;

use bytes::Bytes;

use crate::error::TxnError;
use crate::traits::{StorageServer, WriteSet};
use crate::Version;

/// KATA 2: Implement Multi-Version Concurrency Control (MVCC) snapshot storage.
///
/// For each key, we store a `BTreeMap<Version, Option<Bytes>>` mapping commit
/// versions to either `Some(value)` or `None` (deleted tombstone).
pub struct InMemoryStorage {
    /// Outer key: user key bytes.
    /// Inner map: commit version -> value (or None for delete).
    versions: RwLock<BTreeMap<Bytes, BTreeMap<Version, Option<Bytes>>>>,
}

impl InMemoryStorage {
    pub fn new() -> Self {
        Self {
            versions: RwLock::new(BTreeMap::new()),
        }
    }
}

impl Default for InMemoryStorage {
    fn default() -> Self {
        Self::new()
    }
}

impl StorageServer for InMemoryStorage {
    #[allow(unused_variables)]
    async fn get(
        &self,
        key: &Bytes,
        read_version: Version,
    ) -> Result<Option<Bytes>, TxnError> {
        // TODO (Kata 2a):
        // 1. Acquire a read lock on `self.versions`.
        // 2. Look up `key`. If absent, return `Ok(None)`.
        // 3. Find the greatest version `<= read_version` using:
        //      `history.range(..=read_version).next_back()`
        // 4. Return `Ok(val.clone())` if found (note: `val` is already `Option<Bytes>`!),
        //    or `Ok(None)` if all versions of this key are newer than `read_version`.
        todo!("Kata 2a: implement InMemoryStorage::get")
    }

    #[allow(unused_variables)]
    async fn apply(
        &self,
        commit_version: Version,
        writes: &WriteSet,
    ) -> Result<(), TxnError> {
        // TODO (Kata 2b):
        // 1. Acquire a write lock on `self.versions`.
        // 2. For each `(key, val)` in `writes`, insert `(commit_version, val.clone())`
        //    into that key's version history `BTreeMap`.
        // 3. Return `Ok(())`.
        todo!("Kata 2b: implement InMemoryStorage::apply")
    }
}
