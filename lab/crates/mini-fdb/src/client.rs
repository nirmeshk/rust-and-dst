use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use bytes::Bytes;

use crate::error::TxnError;
use crate::traits::{ReadSet, Resolver, Sequencer, StorageServer, TransactionLog, WriteSet};
use crate::Version;

/// TigerStyle explicit limit: reject oversized transactions before committing.
pub const DEFAULT_MAX_TXN_BYTES: usize = 1024 * 1024; // 1 MiB

/// Static-DI Mini-FDB handle: all 4 architectural roles are injected as generic traits.
pub struct MiniFdb<Seq, Res, Log, Store> {
    pub sequencer: Arc<Seq>,
    pub resolver: Arc<Res>,
    pub tlog: Arc<Log>,
    pub storage: Arc<Store>,
    pub max_txn_bytes: usize,
}

impl<Seq, Res, Log, Store> Clone for MiniFdb<Seq, Res, Log, Store> {
    fn clone(&self) -> Self {
        Self {
            sequencer: Arc::clone(&self.sequencer),
            resolver: Arc::clone(&self.resolver),
            tlog: Arc::clone(&self.tlog),
            storage: Arc::clone(&self.storage),
            max_txn_bytes: self.max_txn_bytes,
        }
    }
}

impl<Seq, Res, Log, Store> MiniFdb<Seq, Res, Log, Store>
where
    Seq: Sequencer,
    Res: Resolver,
    Log: TransactionLog,
    Store: StorageServer,
{
    pub fn new(sequencer: Seq, resolver: Res, tlog: Log, storage: Store) -> Self {
        Self {
            sequencer: Arc::new(sequencer),
            resolver: Arc::new(resolver),
            tlog: Arc::new(tlog),
            storage: Arc::new(storage),
            max_txn_bytes: DEFAULT_MAX_TXN_BYTES,
        }
    }

    /// Starts a new MVCC transaction pinned to the current `read_version`.
    pub async fn begin(&self) -> Transaction<Seq, Res, Log, Store> {
        let read_version = self.sequencer.current_read_version().await;
        Transaction {
            db: self.clone(),
            read_version,
            read_set: BTreeSet::new(),
            write_set: BTreeMap::new(),
        }
    }

    /// KATA 3b: Implement the FoundationDB-style retry loop.
    ///
    /// Uses Rust 2024's `AsyncFnMut` so callers can pass `async |tx| { ... }` cleanly
    /// without lifetime gymnastics!
    ///
    /// Repeatedly opens a fresh transaction, invokes `body(&mut tx).await`, and commits
    /// until it succeeds, hits a non-retryable error, or exhausts `max_retries`.
    #[allow(unused_variables, unused_mut)]
    pub async fn run_txn<T, E, F>(
        &self,
        max_retries: usize,
        mut body: F,
    ) -> Result<T, E>
    where
        F: AsyncFnMut(&mut Transaction<Seq, Res, Log, Store>) -> Result<T, E>,
        E: From<TxnError>,
    {
        // TODO (Kata 3b):
        // Loop for `attempt in 1..=max_retries`:
        // 1. `let mut tx = self.begin().await;`
        // 2. Run `body(&mut tx).await`. If it returns `Err(e)`, propagate immediately (`return Err(e)`).
        // 3. Call `tx.commit().await`:
        //    - `Ok(_commit_ver)` => return `Ok(value)`!
        //    - `Err(err)` if `err.is_retryable()` && `attempt < max_retries` => continue retrying!
        //    - `Err(err)` if `err.is_retryable()` => return `Err(TxnError::RetryLimitExceeded { attempts: attempt, last: Box::new(err) }.into())`
        //    - `Err(err)` (non-retryable) => return `Err(err.into())`
        todo!("Kata 3b: implement MiniFdb::run_txn")
    }
}

/// An in-flight client transaction buffering reads and writes against a snapshot.
pub struct Transaction<Seq, Res, Log, Store> {
    db: MiniFdb<Seq, Res, Log, Store>,
    read_version: Version,
    read_set: ReadSet,
    write_set: WriteSet,
}

impl<Seq, Res, Log, Store> Transaction<Seq, Res, Log, Store>
where
    Seq: Sequencer,
    Res: Resolver,
    Log: TransactionLog,
    Store: StorageServer,
{
    pub fn read_version(&self) -> Version {
        self.read_version
    }

    /// KATA 3a: Read a key with read-your-own-writes semantics and conflict tracking.
    #[allow(unused_variables)]
    pub async fn get(&mut self, key: impl Into<Bytes>) -> Result<Option<Bytes>, TxnError> {
        // TODO (Kata 3a):
        // 1. Convert `key` into `Bytes`.
        // 2. Check `self.write_set` FIRST (read-your-own-writes!):
        //    If present, return `Ok(val.clone())` WITHOUT querying storage.
        // 3. Otherwise, record `key.clone()` in `self.read_set` and query
        //    `self.db.storage.get(&key, self.read_version).await`.
        todo!("Kata 3a: implement Transaction::get")
    }

    /// Buffer a write locally (does not mutate storage until `commit()`).
    pub fn set(&mut self, key: impl Into<Bytes>, value: impl Into<Bytes>) {
        self.write_set.insert(key.into(), Some(value.into()));
    }

    /// Buffer a delete tombstone locally.
    pub fn delete(&mut self, key: impl Into<Bytes>) {
        self.write_set.insert(key.into(), None);
    }

    /// KATA 3c: Commit the transaction through Sequencer -> Resolver -> TLog -> Storage.
    pub async fn commit(self) -> Result<Version, TxnError> {
        // TODO (Kata 3c):
        // 1. Fast path: if `self.write_set.is_empty()` (read-only txn), return `Ok(self.read_version)`.
        // 2. Size check (TigerStyle upper bound): sum `k.len() + v.as_ref().map_or(0, Bytes::len)`
        //    across `self.write_set`. If `> self.db.max_txn_bytes`, return `Err(TxnError::TransactionTooLarge { ... })`.
        // 3. Get `commit_version = self.db.sequencer.advance_commit_version().await`.
        // 4. Call `self.db.resolver.resolve(self.read_version, commit_version, &self.read_set, &self.write_set).await?`.
        // 5. Call `self.db.tlog.append(commit_version, &self.write_set).await?`.
        // 6. Call `self.db.storage.apply(commit_version, &self.write_set).await?`.
        // 7. Return `Ok(commit_version)`.
        todo!("Kata 3c: implement Transaction::commit")
    }
}
