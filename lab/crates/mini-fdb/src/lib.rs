//! Mini-FDB: A FoundationDB-inspired OCC transactional KV engine
//! built progressively across async DI, error handling, perf, and DST phases.

pub mod client;
pub mod error;
pub mod ledger;
pub mod resolver;
pub mod storage;
pub mod tlog;
pub mod traits;

/// Monotonic logical version used for MVCC snapshot reads and OCC commits.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version(pub u64);
