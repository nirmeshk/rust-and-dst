use std::sync::atomic::{AtomicBool, Ordering};

use bytes::Bytes;
use mini_fdb::client::MiniFdb;
use mini_fdb::error::TxnError;
use mini_fdb::ledger::{
    account_key, create_account, encode_u64, get_balance, transfer, LedgerError, TransferOutcome,
};
use mini_fdb::resolver::InMemoryResolver;
use mini_fdb::storage::InMemoryStorage;
use mini_fdb::tlog::{InMemorySequencer, InMemoryTLog};
use mini_fdb::traits::{StorageServer, WriteSet};
use mini_fdb::Version;

fn make_db() -> MiniFdb<InMemorySequencer, InMemoryResolver, InMemoryTLog, InMemoryStorage> {
    MiniFdb::new(
        InMemorySequencer::new(),
        InMemoryResolver::new(100),
        InMemoryTLog::new(),
        InMemoryStorage::new(),
    )
}

#[tokio::test]
async fn kata1_and_2_mvcc_snapshot_isolation() {
    let db = make_db();

    // Commit v1: k = "v1"
    let mut tx1 = db.begin().await;
    tx1.set("k", "v1");
    tx1.commit().await.unwrap();

    // Open a snapshot reader pinned at v1 BEFORE v2 commits
    let mut reader_at_v1 = db.begin().await;

    // Commit v2: k = "v2"
    let mut tx2 = db.begin().await;
    tx2.set("k", "v2");
    tx2.commit().await.unwrap();

    // Snapshot reader must still see "v1", while a new reader sees "v2"
    assert_eq!(reader_at_v1.get("k").await.unwrap(), Some(Bytes::from("v1")));

    let mut reader_at_v2 = db.begin().await;
    assert_eq!(reader_at_v2.get("k").await.unwrap(), Some(Bytes::from("v2")));
}

#[tokio::test]
async fn kata3_read_your_own_writes() {
    let db = make_db();
    let mut tx = db.begin().await;

    tx.set("alpha", "hello");
    assert_eq!(tx.get("alpha").await.unwrap(), Some(Bytes::from("hello")));

    tx.delete("alpha");
    assert_eq!(tx.get("alpha").await.unwrap(), None);
}

#[tokio::test]
async fn kata1_and_3_occ_prevents_write_skew() {
    let db = make_db();

    // Seed: alice = 100, bob = 100
    let mut init = db.begin().await;
    init.set("alice", "100");
    init.set("bob", "100");
    init.commit().await.unwrap();

    // Two concurrent transactions start at the same snapshot
    let mut t1 = db.begin().await;
    let mut t2 = db.begin().await;

    // Both read BOTH accounts (disjoint write sets!)
    let _ = t1.get("alice").await.unwrap();
    let _ = t1.get("bob").await.unwrap();
    t1.set("alice", "0");

    let _ = t2.get("alice").await.unwrap();
    let _ = t2.get("bob").await.unwrap();
    t2.set("bob", "0");

    // T1 commits first -> succeeds
    assert!(t1.commit().await.is_ok());

    // T2 read "alice" which T1 modified -> MUST abort with Conflict!
    let err = t2.commit().await.unwrap_err();
    assert!(matches!(err, TxnError::Conflict { .. }), "expected Conflict, got {err:?}");
}

#[tokio::test]
async fn kata3_tigerstyle_max_txn_size_enforced() {
    let mut db = make_db();
    db.max_txn_bytes = 16;

    let mut tx = db.begin().await;
    tx.set("huge_key", "this_value_is_definitely_over_16_bytes");
    let err = tx.commit().await.unwrap_err();
    assert!(matches!(err, TxnError::TransactionTooLarge { .. }));
}

#[tokio::test]
async fn kata4_ledger_transfer_and_conservation() {
    let db = make_db();
    create_account(&db, "alice", 100).await.unwrap();
    create_account(&db, "bob", 50).await.unwrap();

    let outcome = transfer(&db, "tx-1", "alice", "bob", 40).await.unwrap();
    assert_eq!(outcome, TransferOutcome::Applied);

    assert_eq!(get_balance(&db, "alice").await.unwrap(), 60);
    assert_eq!(get_balance(&db, "bob").await.unwrap(), 90);

    // Overdraft must fail permanently with InsufficientFunds
    let err = transfer(&db, "tx-2", "alice", "bob", 999).await.unwrap_err();
    assert!(matches!(err, LedgerError::InsufficientFunds { .. }));
    assert_eq!(get_balance(&db, "alice").await.unwrap(), 60);
    assert_eq!(get_balance(&db, "bob").await.unwrap(), 90);
}

/// Fault-injecting wrapper around `InMemoryStorage`: applies the FIRST commit
/// successfully, then returns `Err(TxnError::CommitResultUnknown)` as if the
/// reply packet was lost after the commit already landed!
struct DropFirstReplyStorage {
    inner: InMemoryStorage,
    dropped_once: AtomicBool,
}

impl DropFirstReplyStorage {
    fn new() -> Self {
        Self {
            inner: InMemoryStorage::new(),
            dropped_once: AtomicBool::new(false),
        }
    }
}

impl StorageServer for DropFirstReplyStorage {
    async fn get(&self, key: &Bytes, read_version: Version) -> Result<Option<Bytes>, TxnError> {
        self.inner.get(key, read_version).await
    }

    async fn apply(&self, commit_version: Version, writes: &WriteSet) -> Result<(), TxnError> {
        // Apply succeeds durably...
        self.inner.apply(commit_version, writes).await?;
        // ...then the reply is lost once!
        if !self.dropped_once.swap(true, Ordering::SeqCst) {
            return Err(TxnError::CommitResultUnknown);
        }
        Ok(())
    }
}

#[tokio::test]
async fn kata4_idempotent_retry_survives_commit_result_unknown() {
    let storage = DropFirstReplyStorage::new();

    // Pre-seed accounts directly at version 0 so the CommitResultUnknown fault
    // triggers on the `transfer` commit itself!
    let mut seed = WriteSet::new();
    seed.insert(account_key("alice"), Some(encode_u64(100)));
    seed.insert(account_key("bob"), Some(encode_u64(100)));
    storage.inner.apply(Version(0), &seed).await.unwrap();

    let db = MiniFdb::new(
        InMemorySequencer::new(),
        InMemoryResolver::new(100),
        InMemoryTLog::new(),
        storage,
    );

    // First commit lands in storage, returns CommitResultUnknown; run_txn retries automatically.
    // On retry, transfer sees its idempotency key and returns AlreadyApplied WITHOUT double-charging!
    let outcome = transfer(&db, "tx-retry-42", "alice", "bob", 30).await.unwrap();
    assert_eq!(outcome, TransferOutcome::AlreadyApplied);

    // Money conservation holds: 70 + 130 == 200 (NOT 40 + 160)!
    assert_eq!(get_balance(&db, "alice").await.unwrap(), 70);
    assert_eq!(get_balance(&db, "bob").await.unwrap(), 130);
}

#[tokio::test]
async fn kata1_bounded_history_returns_transaction_too_old() {
    let db = MiniFdb::new(
        InMemorySequencer::new(),
        InMemoryResolver::new(2), // Tiny history window: only 2 versions!
        InMemoryTLog::new(),
        InMemoryStorage::new(),
    );

    // Pin an old transaction at version 0
    let mut old_tx = db.begin().await;
    old_tx.set("stale", "write");

    // Advance the DB by 3 commits so version 0 falls behind the 2-version window
    for i in 0..3 {
        let mut tx = db.begin().await;
        tx.set(format!("k{i}"), "v");
        tx.commit().await.unwrap();
    }

    let err = old_tx.commit().await.unwrap_err();
    assert!(
        matches!(err, TxnError::TransactionTooOld { .. }),
        "expected TransactionTooOld, got {err:?}"
    );
}
