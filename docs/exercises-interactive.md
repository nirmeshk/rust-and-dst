# Interactive Browser Exercises

Edit the code directly in each block and click **▶ (Run)** to execute it in the browser via the Rust Playground. Click **↺ (Reset)** to restore the starter code.

---

## Exercise 1 — MVCC Snapshot Lookup (`BTreeMap::range`)

Implement `get_at` so it returns the latest value committed at or before `read_version`—properly handling tombstones (`None` = deleted) and snapshots taken before the key existed.

```rust,editable
use std::collections::BTreeMap;

fn get_at<'a>(
    history: &'a BTreeMap<u64, Option<&'a str>>,
    read_version: u64,
) -> Option<&'a str> {
    // TODO: Use `history.range(..=read_version).next_back()`
    todo!("implement MVCC snapshot lookup")
}

fn main() {
    let mut history = BTreeMap::new();
    history.insert(2, Some("v2"));
    history.insert(5, Some("v5"));
    history.insert(8, None); // deleted at version 8

    assert_eq!(get_at(&history, 1), None);       // before key existed
    assert_eq!(get_at(&history, 2), Some("v2")); // exact match
    assert_eq!(get_at(&history, 4), Some("v2")); // snapshot between v2 and v5
    assert_eq!(get_at(&history, 7), Some("v5")); // before delete
    assert_eq!(get_at(&history, 8), None);       // deleted at v8
    assert_eq!(get_at(&history, 99), None);      // stays deleted

    println!("Exercise 1 passed!");
}
```

---

## Exercise 2 — OCC Conflict Detection (`Resolver`)

Implement `resolve` to reject a commit if *any* key in `read_set` was modified strictly after `read_version`. If there are no conflicts, record every key in `write_set` at `commit_version` and return `Ok(())`.

```rust,editable
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, PartialEq, Eq)]
struct Conflict {
    key: String,
    conflicting_version: u64,
}

#[derive(Default)]
struct MiniResolver {
    last_modified: BTreeMap<String, u64>,
}

impl MiniResolver {
    fn resolve(
        &mut self,
        read_version: u64,
        commit_version: u64,
        read_set: &BTreeSet<String>,
        write_set: &[&str],
    ) -> Result<(), Conflict> {
        // TODO:
        // 1. For each key in `read_set`, check if `self.last_modified.get(key)` > `read_version`.
        //    If so, return `Err(Conflict { key: key.clone(), conflicting_version: ver })`.
        // 2. Otherwise, record every key in `write_set` at `commit_version` and return `Ok(())`.
        todo!("implement OCC conflict check")
    }
}

fn main() {
    let mut resolver = MiniResolver::default();

    // Seed: alice and bob written at v1
    resolver.resolve(0, 1, &BTreeSet::new(), &["alice", "bob"]).unwrap();

    // Classic write-skew pair: both read alice & bob at v1, write disjoint keys
    let read_both: BTreeSet<String> = ["alice", "bob"].into_iter().map(String::from).collect();

    // T1 commits first at v2 (writes alice) -> succeeds
    assert_eq!(resolver.resolve(1, 2, &read_both, &["alice"]), Ok(()));

    // T2 tries to commit at v3 (read at v1, writes bob) -> MUST conflict on alice!
    assert_eq!(
        resolver.resolve(1, 3, &read_both, &["bob"]),
        Err(Conflict {
            key: "alice".to_string(),
            conflicting_version: 2,
        })
    );

    println!("Exercise 2 passed!");
}
```

---

## Exercise 3 — Shared State with `Arc<Mutex<T>>`

Spawn 4 threads that each record a deposit into a shared `Ledger`, ensuring total conservation and no lost updates.

```rust,editable
use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Default, Debug)]
struct Ledger {
    total_cents: u64,
    tx_count: u64,
}

impl Ledger {
    fn deposit(&mut self, cents: u64) {
        self.total_cents += cents;
        self.tx_count += 1;
    }
}

fn main() {
    let ledger = Arc::new(Mutex::new(Ledger::default()));
    let deposits = [100, 250, 50, 600];

    let mut handles = Vec::new();
    for amount in deposits {
        // TODO: Clone the Arc, spawn a thread that locks `ledger` and calls `deposit(amount)`,
        // and push the JoinHandle onto `handles`.
        let _ = (&ledger, amount);
        todo!("spawn worker thread");
    }

    for h in handles {
        h.join().unwrap();
    }

    let final_state = ledger.lock().unwrap();
    assert_eq!(final_state.total_cents, 1000);
    assert_eq!(final_state.tx_count, 4);
    println!("Exercise 3 passed: {final_state:?}");
}
```

---

## Exercise 4 — Stackless Coroutine State Machine (`Poll`)

Build a two-step stackless state machine (just like `06 — Stackful vs. Stackless Coroutines`): first wait for `a`, then wait for `b`, then return `Poll::Ready(a + b)`.

```rust,editable
use std::task::Poll::{self, Pending, Ready};

enum AddTwoReads {
    WaitingFirst,
    WaitingSecond { first: u32 },
    Done,
}

impl AddTwoReads {
    fn new() -> Self {
        Self::WaitingFirst
    }

    fn poll_with(&mut self, incoming: Option<u32>) -> Poll<u32> {
        // TODO:
        // - If WaitingFirst and `incoming` is Some(a), transition to WaitingSecond { first: a } and return Pending.
        // - If WaitingSecond { first } and `incoming` is Some(b), transition to Done and return Ready(first + b).
        // - If `incoming` is None, stay in the current state and return Pending.
        // - If already Done, panic!("polled after completion").
        let _ = incoming;
        todo!("implement 2-step state machine")
    }
}

fn main() {
    let mut fut = AddTwoReads::new();
    assert_eq!(fut.poll_with(None), Pending);
    assert_eq!(fut.poll_with(Some(20)), Pending);
    assert_eq!(fut.poll_with(None), Pending);
    assert_eq!(fut.poll_with(Some(40)), Ready(60));
    println!("Exercise 4 passed!");
}
```
