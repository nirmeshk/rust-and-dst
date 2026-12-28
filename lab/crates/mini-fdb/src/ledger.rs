use bytes::Bytes;
use thiserror::Error;

use crate::client::MiniFdb;
use crate::error::TxnError;
use crate::traits::{Resolver, Sequencer, StorageServer, TransactionLog};

/// Domain + transaction error type for the Double-Entry Ledger workload.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum LedgerError {
    #[error("account '{0}' not found")]
    AccountNotFound(String),

    #[error("insufficient funds in '{account}': have {available}, need {requested}")]
    InsufficientFunds {
        account: String,
        available: u64,
        requested: u64,
    },

    #[error("invalid transfer: {0}")]
    InvalidTransfer(String),

    /// Automatically wraps any `TxnError` via `?`!
    #[error(transparent)]
    Txn(#[from] TxnError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferOutcome {
    Applied,
    AlreadyApplied,
}

pub fn account_key(name: &str) -> Bytes {
    Bytes::from(format!("acct:{name}"))
}

pub fn idempotency_key(transfer_id: &str) -> Bytes {
    Bytes::from(format!("tx:{transfer_id}"))
}

pub fn encode_u64(v: u64) -> Bytes {
    Bytes::copy_from_slice(&v.to_le_bytes())
}

pub fn decode_u64(b: &Bytes) -> u64 {
    let arr: [u8; 8] = b
        .as_ref()
        .try_into()
        .expect("corrupted balance bytes: expected 8-byte u64");
    u64::from_le_bytes(arr)
}

/// Seed an account with an initial balance (helper for tests).
pub async fn create_account<Seq, Res, Log, Store>(
    db: &MiniFdb<Seq, Res, Log, Store>,
    name: &str,
    initial_cents: u64,
) -> Result<(), LedgerError>
where
    Seq: Sequencer,
    Res: Resolver,
    Log: TransactionLog,
    Store: StorageServer,
{
    db.run_txn(5, async |tx| {
        tx.set(account_key(name), encode_u64(initial_cents));
        Ok(())
    })
    .await
}

pub async fn get_balance<Seq, Res, Log, Store>(
    db: &MiniFdb<Seq, Res, Log, Store>,
    name: &str,
) -> Result<u64, LedgerError>
where
    Seq: Sequencer,
    Res: Resolver,
    Log: TransactionLog,
    Store: StorageServer,
{
    let mut tx = db.begin().await;
    let raw = tx
        .get(account_key(name))
        .await?
        .ok_or_else(|| LedgerError::AccountNotFound(name.to_string()))?;
    Ok(decode_u64(&raw))
}

/// KATA 4: Implement an IDEMPOTENT double-entry transfer on top of Mini-FDB!
///
/// Must survive `TxnError::Conflict` AND `TxnError::CommitResultUnknown` retries
/// without ever double-charging `from` or double-crediting `to`.
#[allow(unused_variables)]
pub async fn transfer<Seq, Res, Log, Store>(
    db: &MiniFdb<Seq, Res, Log, Store>,
    transfer_id: &str,
    from: &str,
    to: &str,
    amount: u64,
) -> Result<TransferOutcome, LedgerError>
where
    Seq: Sequencer,
    Res: Resolver,
    Log: TransactionLog,
    Store: StorageServer,
{
    // TODO (Kata 4):
    // 1. Validate inputs upfront (before starting a txn):
    //    - `amount == 0` or `from == to` => return `Err(LedgerError::InvalidTransfer(...))`.
    // 2. Call `db.run_txn(10, async |tx| { ... }).await`:
    //    a) Check `idempotency_key(transfer_id)` via `tx.get(...)`.
    //       If `Some(_)`, this transfer already committed (e.g., before a CommitResultUnknown)!
    //       Return `Ok(TransferOutcome::AlreadyApplied)` without mutating balances.
    //    b) Read `from` and `to` balances via `tx.get(account_key(...))`.
    //       Return `LedgerError::AccountNotFound` if either is missing.
    //    c) Check `from_bal < amount` => return `LedgerError::InsufficientFunds { ... }`.
    //    d) Write updated `from` (`from_bal - amount`), updated `to` (`to_bal + amount`),
    //       AND mark `idempotency_key(transfer_id)` as committed (e.g. `Bytes::from_static(b"1")`).
    //    e) Return `Ok(TransferOutcome::Applied)`.
    todo!("Kata 4: implement idempotent ledger::transfer")
}
