# Socratic Warm-Up 01 — Before Coding Milestone 1

Take 2 minutes to write down a 1–2 sentence prediction for each question *before* looking at the code or running `cargo test`. (No spoilers here—we'll debrief your answers together.)

1. **Read-Your-Own-Writes:**
   Inside a single transaction, a client calls `tx.set("k", "v2")` and then `tx.get("k")`.
   - What must `tx.get("k")` return?
   - Should `"k"` be added to `read_set` in this case, or not? Why does that matter if another transaction concurrently writes `"k"`?

2. **Write Skew Under OCC:**
   Suppose Alice has `$100` and Bob has `$100`.
   - `T1` reads Alice (`$100`), checks `Alice + Bob >= $150` by reading Bob (`$100`), and sets Alice = `$0`.
   - Concurrently at the *same* `read_version`, `T2` reads Alice (`$100`) and Bob (`$100`), sees `$200 >= $150`, and sets Bob = `$0`.
   - Notice `T1` only writes Alice, and `T2` only writes Bob—their **write sets are disjoint**!
   - Does our OCC `Resolver` (which checks `read_set` vs. committed `write_set`) catch this? Walk through what happens when `T1` commits first and `T2` tries to commit second.

3. **Surviving `CommitResultUnknown`:**
   A client calls `transfer(id = "tx-99", Alice -> Bob, $50)`. The server commits it to `TLog`, then the reply drops, so the client receives `Err(TxnError::CommitResultUnknown)` and retries `transfer(id = "tx-99", Alice -> Bob, $50)`.
   - Using *only* `tx.get` and `tx.set` on our KV store, what extra key do you read and write inside the transaction so the retry is guaranteed not to move `$50` twice?
