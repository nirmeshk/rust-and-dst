# 02 — Mini-FDB: Async DI, Error Taxonomy & OCC Basics

A tight reference sheet for **Milestone 1** in `lab/crates/mini-fdb/`. Keep this open while you implement the `todo!()` katas and make `cargo test` go green.

---

## 1. Async DI Traits in Modern Rust (Why `async fn` Breaks `dyn`)

In Doc 1 we saw two DI styles: static generics (`<R: UserRepository>`) and dynamic trait objects (`Arc<dyn UserRepository + Send + Sync>`). Once methods become `async`, a crucial rule kicks in:

- Every `async fn` desugars to returning an **anonymous compiler-generated `Future` state machine** (`-> impl Future<Output = T>`).
- Each concrete implementor (`InMemoryStorage`, `DiskStorage`, `NetworkStorage`) generates a *different* `Future` struct with a *different* byte size.
- Because `dyn StorageServer` requires every vtable slot to have a single known return size, **a trait with `async fn` (or `-> impl Future`) is NOT `dyn`-compatible**.

### The Two Idiomatic Solutions

- **Option A — Static Async DI (Zero-Allocation, Used in Mini-FDB Core):**
  Write `fn get(...) -> impl Future<Output = ...> + Send;` (RPITIT — Return Position `impl Trait` in Traits) and wire services with generics: `MiniFdb<Seq, Res, Log, Store>`.
  - Why write `-> impl Future<...> + Send` instead of bare `async fn` in a public trait? Adding `+ Send` guarantees the returned future can be moved across worker threads by `tokio::spawn`!
  - Zero heap boxing per call, zero proc macros, full monomorphization/inlining.

- **Option B — Dynamic Async DI (Boxed Futures):**
  When you genuinely need a heterogeneous collection (`Vec<Box<dyn ...>>`) or want to erase generic parameters at a top-level boundary, return a heap-allocated, pinned trait object future:
  ```rust
  type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;
  ```
  (The `async-trait` crate simply generates this `Pin<Box<dyn Future>>` boilerplate for you—at the cost of one small heap allocation per async call.)

---

## 2. Mini-FDB's 4-Role OCC Commit Protocol

FoundationDB decouples **ordering**, **conflict detection**, **durability**, and **storage** into four clean roles (each a DI trait in `src/traits.rs`):

1. **Begin (`Sequencer::next_read_version`):** Client grabs a consistent `read_version` (MVCC snapshot timestamp).
2. **Read & Buffer Locally (`Transaction::get` / `set`):**
   - `get(key)` checks the transaction's local `write_set` first (**read-your-own-writes**), otherwise queries `StorageServer::get(key, read_version)` and records `key` in `read_set`.
   - `set(key, val)` buffers the mutation in `write_set` locally (nothing hits storage yet!).
3. **Resolve (`Resolver::resolve`):** On `commit()`, the client sends `(read_version, read_set, write_set)` to the OCC `Resolver`:
   - If `read_version` is older than the resolver's retained history window -> `Err(TxnError::TransactionTooOld)`.
   - If *any* key in `read_set` was written by a committed txn with `commit_version > read_version` -> `Err(TxnError::Conflict)`.
   - Otherwise, assign `commit_version`, record the written keys in the resolver's conflict history, and approve!
4. **Persist & Apply (`TransactionLog::append` -> `StorageServer::apply`):**
   - Append `(commit_version, write_set)` durably to `TLog`, then apply the versioned mutations to `StorageServer`.

*Deterministic note:* Notice we use `BTreeMap` and `BTreeSet` (not `HashMap` / `HashSet`) inside `Resolver`, `StorageServer`, and `Transaction` so iteration order is 100% deterministic from day one—setting us up for single-seed DST later!

---

## 3. Three-Tier Error Taxonomy (`thiserror`)

In production Rust, **don't flatten everything into `anyhow::Error` or `String`**. Library callers (like our `run_txn` retry loop) need to pattern-match on *how* to react:

- **Retryable transient / concurrency errors (`is_retryable() == true`):**
  - `TxnError::Conflict` — OCC detected a concurrent write; retry with a fresh `read_version`.
  - `TxnError::TransactionTooOld` — snapshot fell behind resolver/MVCC retention; retry fresh.
  - `TxnError::Transient(String)` — temporary timeout or busy backend; retry with backoff.
- **Ambiguous outcome (the famous FDB error!):**
  - `TxnError::CommitResultUnknown` — the network/reply failed *after* the commit may have already hit `TLog`. **Safe to retry ONLY if your transaction is idempotent** (see Kata 4!).
- **Permanent domain / client errors (`is_retryable() == false`):**
  - `TxnError::TransactionTooLarge { bytes, max_bytes }` — TigerStyle explicit upper bound exceeded; retrying won't help.
  - Domain errors wrapped by the caller (e.g., `LedgerError::InsufficientFunds`, `LedgerError::InvalidAmount`).
- **Fatal invariant violations (TigerStyle `assert!` / `panic!`):**
  - Never turn a broken internal invariant (e.g., `commit_version <= last_commit_version` or `sum(balances)` changed!) into a retryable `Err`—crash loudly so DST catches it immediately!

---

## 4. Your Milestone 1 Katas (`lab/crates/mini-fdb/`)

Run `cd ~/workspace/rust-and-dst/lab && cargo test`—you'll see 7 failing tests waiting for your implementation across 4 focused files:

1. **Kata 1 (`src/resolver.rs`):** Implement `InMemoryResolver::resolve` (OCC conflict check + bounded history window).
2. **Kata 2 (`src/storage.rs`):** Implement `InMemoryStorage::get` & `apply` (MVCC snapshot lookup at `<= read_version` using `BTreeMap::range`).
3. **Kata 3 (`src/client.rs`):** Implement `Transaction::get`, `set`, `commit`, and `MiniFdb::run_txn` (read-your-own-writes + retry loop handling `Conflict` & `CommitResultUnknown`).
4. **Kata 4 (`src/ledger.rs`):** Implement `transfer(...)` as an **idempotent** double-entry transaction using only `tx.get` / `tx.set` so a simulated `CommitResultUnknown` retry never double-charges!

Once all 7 tests pass, we'll review your code like a senior Rust team, log takeaways in `journal.md`, and move to **Milestone 2 (Criterion benchmarks + hot-account contention profiling)**!
