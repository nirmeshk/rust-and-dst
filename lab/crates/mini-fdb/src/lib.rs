//! Mini-FDB: A FoundationDB-inspired OCC transactional KV engine
//! built progressively across async DI, error handling, perf, and DST phases.

/// Monotonic logical version used for MVCC snapshot reads and OCC commits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version(pub u64);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_ordering_works() {
        assert!(Version(1) < Version(2));
    }
}
