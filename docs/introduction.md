# Building & Verifying Fault-Tolerant Systems in Rust

Welcome to the interactive reference book for the **Mini-FDB** Rust & verification repository.

## Why This Book Exists

Introductory Rust resources teach language syntax on small CLI tools, while distributed-systems talks discuss **FoundationDB simulation**, **TigerStyle**, **Shuttle**, **Turmoil**, and **Hydro** at a high level. This book bridges the two at the code level—building one production-oriented system (**Mini-FDB**, an Optimistic Concurrency Control transactional KV engine verified by a double-entry ledger) so advanced Rust patterns around async concurrency, error handling, performance, and deterministic fault injection are learned inside real, tested code.

## How to Use This Book

- **Editable browser drills:** Code blocks tagged `rust,editable` open in an inline Ace editor backed by the Rust Playground. Click **▶ (Run)** to compile and execute, or **↺ (Reset)** to restore the starter code.
- **Run locally with live reload:**
  ```zsh
  mdbook serve -n 127.0.0.1 -p 3000 --open
  ```
- **Run full Cargo examples and katas:** Multi-file code, benchmarks, and DST harnesses live in the root Cargo workspace (`cargo run --example` and `cargo test -p mini-fdb`).

Start with [01 — Rust impl, Traits, and OOP Guide](./01-rust-impl-traits-and-oop-guide.md), or jump straight into [Browser Exercises](./exercises-interactive.md) to try editing and running Rust right in the browser.
