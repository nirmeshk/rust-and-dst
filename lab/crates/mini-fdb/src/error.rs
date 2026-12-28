use thiserror::Error;

use crate::Version;

/// Three-tier transaction error taxonomy modeled after FoundationDB.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum TxnError {
    /// OCC conflict: a key in our `read_set` was modified after our `read_version`.
    #[error("transaction conflict (read_version={read_version:?}, conflicting_version={conflicting_version:?})")]
    Conflict {
        read_version: Version,
        conflicting_version: Version,
    },

    /// Our `read_version` fell behind the resolver's retained conflict window.
    #[error("transaction too old (read_version={read_version:?}, min_supported={min_supported:?})")]
    TransactionTooOld {
        read_version: Version,
        min_supported: Version,
    },

    /// Ambiguous outcome: the commit may or may not have landed in TLog.
    /// Callers may ONLY retry if the transaction body is idempotent!
    #[error("commit result unknown — transaction may have committed")]
    CommitResultUnknown,

    /// Transient operational error (timeout, overloaded queue, temporary I/O glitch).
    #[error("transient error: {0}")]
    Transient(String),

    /// Explicit TigerStyle upper-bound violation (permanent — retrying won't help).
    #[error("transaction too large: {bytes} bytes exceeds limit {max_bytes}")]
    TransactionTooLarge { bytes: usize, max_bytes: usize },

    /// Retry budget exhausted in `run_txn`.
    #[error("exceeded max retries ({attempts}); last error: {last}")]
    RetryLimitExceeded { attempts: usize, last: Box<TxnError> },
}

impl TxnError {
    /// Returns true if retrying a fresh transaction (assuming idempotency on
    /// `CommitResultUnknown`) is appropriate.
    pub fn is_retryable(&self) -> bool {
        matches!(
            self,
            TxnError::Conflict { .. }
                | TxnError::TransactionTooOld { .. }
                | TxnError::CommitResultUnknown
                | TxnError::Transient(_)
        )
    }
}
