# Rust & Deterministic Simulation Testing (DST)

A hands-on engineering track for building **idiomatic, high-performance, fault-tolerant Rust**—bridging core language mechanics, production async I/O, structured error handling, performance engineering, and simulation-driven verification inspired by **FoundationDB**, **TigerBeetle**, and **Jane Street–style Socratic reasoning**.

---

## Project Backbone: Mini-FDB (OCC Transaction Engine + Ledger Workload)

Every phase from Milestone 2 onward grows one unified Cargo workspace (`lab/`): a **FoundationDB-inspired general-purpose Optimistic Concurrency Control (OCC) transactional KV engine** (`begin` / `get` / `set` / `commit`), driven and verified by a **Double-Entry Ledger workload** on top.

### Core Architectural Roles (All Injected via DI Traits)
- **`Sequencer`:** Hands out monotonic `read_version` and `commit_version` timestamps.
- **`Resolver` (OCC):** Detects read/write conflicts against recently committed versions—returns a retryable `Conflict` or approves the commit.
- **`TransactionLog` (`TLog` / WAL):** Durably appends committed mutation batches (backed in Phase 4 by an injected `BlockStorage` trait: `tokio::fs` in prod, fault-injecting `SimDisk` in DST).
- **`StorageServer` (MVCC):** Applies committed TLog batches into versioned storage and serves snapshot reads at `read_version`.
- **`Clock` & `Rng`:** Injected time and deterministic PRNG—zero ambient `SystemTime::now()` or `thread_rng()` in core logic.
- **Ledger Client Workload (Test & Oracle Driver):** Runs concurrent idempotent transfers (`A -> B`) as transactions on top of Mini-FDB, enforcing unforgiving invariants: **conservation of money (`sum(balances) == constant`)**, **no write skew / lost updates**, **exact-once idempotency**, and **strict serializability**.

---

## Index

### Reading & Running Locally (`mdBook` + Cargo)
- **Interactive Book (`mdBook`):** All chapters in `docs/` are rendered by [mdBook](https://rust-lang.github.io/mdBook/) ([book.toml](./book.toml), [docs/SUMMARY.md](./docs/SUMMARY.md)) with an inline browser editor (`editable = true`) backed by the Rust Playground (`play.rust-lang.org`).
  - Serve locally with live reload:
    ```zsh
    mdbook serve -n 127.0.0.1 -p 3000 --open
    ```
  - Only edit Markdown files under `docs/` (and register new pages in `docs/SUMMARY.md`); `book/` is generated build output and gitignored.
  - Tag any code fence `rust,editable` to make it editable and runnable in the browser, or `rust,ignore` for static snippets.
- **Local Cargo Lab (`lab/`):** This repo is a standalone Rust workspace—run standard Cargo commands straight from the repo root:
  ```zsh
  cargo check --workspace --all-targets   # verify all crates, examples, and tests compile
  cargo test -p mini-fdb                  # run the Mini-FDB kata tests (fail on todo!() until implemented)

  # Run standalone tutorial examples directly from docs 01, 05, and 06:
  cargo run --example 01_event_sink
  cargo run --example 05_histogram
  cargo run --example 05_tokio_actor
  cargo run --example 06_stackless_chain
  ```

### Official Rust Book Prerequisites
- [The Rust Book — Ch. 16: Fearless Concurrency](https://doc.rust-lang.org/book/ch16-00-concurrency.html) (`Mutex`, `Arc`, `Send`/`Sync`, channels)
- [The Rust Book — Ch. 17: Async and Await](https://doc.rust-lang.org/book/ch17-00-async-await.html) (`Future`, `async`/`await`, async traits)

### Guides & Design Docs
- [01 — Rust impl, Traits, and OOP Guide](./docs/01-rust-impl-traits-and-oop-guide.md) *(core `struct`/`enum`/`impl`/`trait`, DI, `dyn`, `Arc`, `Send`/`Sync`)*
- [02 — Mini-FDB: Async DI, Error Taxonomy & OCC Basics](./docs/02-mini-fdb-async-di-errors-and-perf.md) *(Milestone 1 reference sheet)*
- `docs/03-testing-with-shuttle-turmoil-and-hydro.md` *(planned)*
- `docs/04-tigerbeetle-fdb-dst-playbook-and-code-standard.md` *(planned)*
- [05 — Shared state vs. message passing](./docs/05-shared-state-vs-message-passing.md)
- [06 — Stackful vs. stackless coroutines](./docs/06-stackful-vs-stackless.md)

### Exercises, Code & Retention
- [Interactive Browser Exercises](./docs/exercises-interactive.md) — `rust,editable` Playground drills (MVCC, OCC, `Arc<Mutex>`, stackless `Poll`)
- [Socratic Warm-Up 01](./exercises/01-socratic-warmup.md) — Jane Street–style predict-before-coding prompts
- [lab/](./lab/) — Cargo workspace (`crates/mini-fdb`)
- [journal.md](./journal.md) — Aha & Bug Log (real compiler errors, borrow-checker fights, and DST seeds hit along the way)

---

## How We Make It Stick (Working Protocol)
1. **Docs stay short; code comes first.** Docs are tight reference sheets—every concept is followed immediately by a coding milestone in `lab/` with `todo!()` stubs and failing tests you implement yourself.
2. **Predict before you run (Jane Street style).** Commit to a 1–2 sentence prediction before seeing the answer or running a tricky test.
3. **Code review, not auto-rewrites.** Fight `rustc` and the borrow checker first; get senior-engineer reviews on ownership, allocations, error types, and edge cases.
4. **Intentional bug hunts.** Break working components with realistic concurrency/partition/crash bugs and write the Shuttle/Turmoil/DST seed that catches them.
5. **Log real mistakes in [journal.md](./journal.md).** Record 3–5 bullet takeaways after each milestone.

---

## Master To-Do Plan

### Phase 1: Core Rust Type System & Architectural Patterns
- [x] `impl` blocks, inherent methods vs. associated functions, `Self` vs. `self`
- [x] Stack vs. heap, `Box`, `Rc`, `Arc` (and contrast with Java GC / C++ `std::shared_ptr`)
- [x] Composition, closed sets (`enum` + `match`), open sets (`Vec<Box<dyn Trait>>`)
- [x] Static DI (`<R: Trait>`) vs. Dynamic DI (`Arc<dyn Trait + Send + Sync>`), plus `Send` & `Sync`
- [x] Local Rust toolchain (`rustup` / `cargo`) + GitHub repo + Cargo workspace scaffolded
- [ ] Optional follow-ups: default trait methods, orphan rule / newtype pattern, stdlib trait cheatsheet (`Debug`, `Display`, `Eq`/`Hash`, `From`/`Into`, `Drop`)

### Phase 2: Mini-FDB — Production Async I/O, DI, Error Handling & Performance
- [ ] **Async DI architecture:** Async traits for `Sequencer`, `Resolver`, `TransactionLog`, `StorageServer`, and `Clock`; static generics vs. `dyn`-compatible async traits
- [ ] **In-process Mini-FDB v1 + Ledger client:** Snapshot reads (`read_version`), buffered writes (`read_set` / `write_set`), OCC conflict resolution, and an idempotent retryable `run_txn` loop
- [ ] **Production error taxonomy (`thiserror`):**
  - *Retryable:* `Conflict`, `StorageLag`, `Timeout`
  - *Ambiguous:* `CommitResultUnknown` (forces idempotent transaction design)
  - *Permanent domain errors:* `InsufficientFunds`, `TransactionTooLarge`, `InvalidKey`
  - *Fatal invariant violations:* TigerStyle panics
  - Cancellation safety in `tokio::select!` and graceful shutdown
- [ ] **Performance engineering & benchmarking:**
  - `criterion` microbenchmarks (static vs. `dyn`, `bytes::Bytes` zero-copy, MVCC lookup, Resolver conflict check)
  - Ledger contention load harness (`p50`/`p99`/`p99.9` HDR histograms): coarse `RwLock` vs. sharded locks vs. batched Commit Proxy / single-threaded Resolver + group commit
  - Allocation profiling (`dhat` / `iai-callgrind`)
- [ ] **Socratic Exercise Set 2:** `CommitResultUnknown` idempotency, lock-across-`.await` deadlocks, write-skew proofs, allocation hot-path hunts

### Phase 3: Concurrency & Distributed Simulation Testing (Shuttle, Turmoil & Hydro)
- [ ] **Shuttle (AWS Labs):** `cfg(shuttle)` concurrency shim; PCT & random interleavings on concurrent `tx.commit()` and overlapping Ledger transfers (`A -> B` racing `B -> A`)
- [ ] **Turmoil (Tokio):** Separate Mini-FDB roles onto simulated hosts (`Client`, `CommitProxy`, `Resolver`, `TLog`, `StorageServer`); asymmetric partitions, delays, drops, crash/restart, and `CommitResultUnknown` recovery
- [ ] **Hydro (UC Berkeley):** Express `Client -> Proxy -> Resolver -> TLog -> StorageServer` with location-typed streams (`Process`, `Cluster`, `Tick`) and run `hydro_lang` deterministic simulation (reordering, drops, batching, node failures)
- [ ] **Socratic Exercise Set 3:** Predict the exact interleaving or partition violating safety *before* running Shuttle/Turmoil

### Phase 4: TigerBeetle & FoundationDB DST Playbook + Code Standard Checklist
- [ ] **Zero ambient non-determinism (Sans-I/O):** Ban direct `SystemTime::now()`, `Instant::now()`, `thread_rng()`, raw sockets/files, and randomized `HashMap` (`RandomState`) inside core state machines
- [ ] **Storage & disk fault injection (`BlockStorage` / `SimDisk`):** Un-fsynced write loss on crash, torn/partial sector writes, misdirected reads/writes, bit flips (CRC32 checksums), slow/grey-failing disks
- [ ] **`BUGGIFY` (FDB) & Swarm Testing:** Deterministic rare-path fault triggers + per-seed random fault subsets
- [ ] **TigerStyle engineering:** Paired precondition/postcondition assertions (crash on invariant bugs, return `Err` on operational faults) + explicit upper bounds on every queue, batch, history window, and retry loop
- [ ] **VOPR-style global oracles:** Reference model checking conservation of money, exact-once idempotency, and strict serializability on every tick, reproducible from a single 64-bit seed

#### Code Standard & Test Gate Checklist (Refined in Doc 4)
- [ ] Core state machines (`Resolver`, MVCC, WAL) are Sans-I/O and 100% deterministic
- [ ] Every queue, transaction payload, Resolver window, retry loop, and buffer has an explicit upper bound and backpressure policy
- [ ] Clear split between invariant assertions (panic) and operational/txn errors (typed `Result`)
- [ ] Paired precondition/postcondition invariants + global Ledger/serializability oracle in simulation
- [ ] Seed-reproducible suites pass across unit tests, `shuttle`, `turmoil`, `SimDisk` + `BUGGIFY` swarm seeds, and `criterion` perf baselines
