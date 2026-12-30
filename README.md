# Building & Verifying Fault-Tolerant Systems in Rust

*Code-level async concurrency, performance, and deterministic testing (Shuttle, Turmoil, Hydro, FoundationDB & TigerBeetle techniques).*

Experienced engineers picking up Rust often hit a gap: introductory books teach syntax on small CLI tools, while distributed-systems articles discuss **FoundationDB simulation**, **TigerStyle**, **Shuttle**, **Turmoil**, and **Hydro** at a high level without showing how the code is actually structured, benchmarked, and tested.

This repository is an open, code-level reference book and runnable Cargo lab aimed at closing that gap. Inspired by Joe Hellerstein's [*No Room for Bugs*](https://jhellerstein.github.io/blog/no-room-for-bugs/)—shrinking the space where bugs can live by raising the floor with stronger type systems and tightening the screens with deterministic testing—this repo puts those ideas into practice in one evolving system (**Mini-FDB**, an Optimistic Concurrency Control transactional KV engine verified by a double-entry ledger). We do not write contrived snippets just to showcase niche language features; instead, advanced Rust concepts—error handling, async concurrency, trait design, and performance discipline—appear embedded in production-oriented code that we benchmark and exercise with **Shuttle**, **Turmoil**, **Hydro**, simulated disk faults, and `BUGGIFY`.

## Approach

- **Code-level depth:** Every technique—Sans-I/O traits, OCC conflict resolution, `CommitResultUnknown` retries, torn-write recovery, and paired assertions—is backed by runnable Rust code, an injected fault, and a reproducible seed.
- **Production-shaped code over isolated demos:** Rather than dedicating standalone tutorials to synthetic syntax examples, idiomatic Rust patterns are learned in context inside a realistic transactional storage engine.
- **Active learning:** Chapters pair focused write-ups with in-browser editable Playground drills (`mdBook`), standalone `cargo run --example` programs, `cargo test` katas, and Jane Street–style Socratic "predict before you run" prompts.

## Prerequisites & References

This is a growing list of external references and inspirations we rely on rather than duplicating foundational material:

- [Joe Hellerstein — *No Room for Bugs*](https://jhellerstein.github.io/blog/no-room-for-bugs/) — core motivation for combining stronger compile-time guarantees (Rust, Hydro) with simulation and model checking to leave bugs nowhere to hide.
- [The Rust Book — Ch. 16 (Fearless Concurrency)](https://doc.rust-lang.org/book/ch16-00-concurrency.html) and [Ch. 17 (Async and Await)](https://doc.rust-lang.org/book/ch17-00-async-await.html) for core concurrency and async fundamentals.
- [Rust By Practice](https://practice.rs) for standalone Rust syntax drills.

## Quickstart

This repository is a standalone Rust workspace and `mdBook`—run everything directly from the repo root:

```zsh
# Read the book & edit/run exercises in the browser (requires `cargo install mdbook`)
mdbook serve -n 127.0.0.1 -p 3000 --open

# List and run standalone chapter examples
cargo run --example
cargo run --example 05_tokio_actor

# Verify the workspace and run the Mini-FDB kata tests (`todo!()` until implemented)
cargo check --workspace --all-targets
cargo test -p mini-fdb
```

## Repo Map

- [docs/SUMMARY.md](./docs/SUMMARY.md) — single table of contents for all chapters and in-browser editable drills (`docs/`)
- [lab/crates/mini-fdb/](./lab/crates/mini-fdb/) — the evolving Mini-FDB OCC transaction engine and double-entry ledger katas
- [lab/crates/tutorials/examples/](./lab/crates/tutorials/examples/) — runnable examples from the guides (`cargo run --example ...`)
- [exercises/](./exercises/) — Jane Street–style Socratic warm-ups and bug hunts
- [ROADMAP.md](./ROADMAP.md) & [journal.md](./journal.md) — internal build roadmap, TigerStyle/FDB test checklist, and bug/aha log
