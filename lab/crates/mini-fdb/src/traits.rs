use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;

use bytes::Bytes;

use crate::error::TxnError;
use crate::Version;

/// A mutation batch produced by a committing transaction.
/// `Some(bytes)` sets a key; `None` deletes it (tombstone).
pub type WriteSet = BTreeMap<Bytes, Option<Bytes>>;
pub type ReadSet = BTreeSet<Bytes>;

/// Hands out monotonic logical versions for MVCC snapshots and commits.
pub trait Sequencer: Send + Sync {
    fn current_read_version(&self) -> impl Future<Output = Version> + Send;
    fn advance_commit_version(&self) -> impl Future<Output = Version> + Send;
}

/// Optimistic Concurrency Control (OCC) conflict detector.
pub trait Resolver: Send + Sync {
    /// Checks `read_set` against all commits with `version > read_version`.
    /// On success, records `write_set` at `commit_version` and returns `Ok(())`.
    fn resolve(
        &self,
        read_version: Version,
        commit_version: Version,
        read_set: &ReadSet,
        write_set: &WriteSet,
    ) -> impl Future<Output = Result<(), TxnError>> + Send;
}

/// Durable append-only transaction log (WAL).
pub trait TransactionLog: Send + Sync {
    fn append(
        &self,
        commit_version: Version,
        writes: &WriteSet,
    ) -> impl Future<Output = Result<(), TxnError>> + Send;
}

/// Multi-Version Concurrency Control (MVCC) key-value storage.
pub trait StorageServer: Send + Sync {
    /// Returns the value of `key` as of `read_version` (i.e. the latest committed
    /// version `<= read_version`), or `None` if absent or deleted.
    fn get(
        &self,
        key: &Bytes,
        read_version: Version,
    ) -> impl Future<Output = Result<Option<Bytes>, TxnError>> + Send;

    /// Applies a committed mutation batch at `commit_version`.
    fn apply(
        &self,
        commit_version: Version,
        writes: &WriteSet,
    ) -> impl Future<Output = Result<(), TxnError>> + Send;
}
