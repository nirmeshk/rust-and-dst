# 05 — Shared state vs. message passing in Rust

## 1. Who increments the counter?

A service counts completed requests. Both designs must count every completion exactly once. The difference is which thread changes the number.

| | Shared state | Message passing |
|---|---|---|
| Request worker | Calls count.fetch_add(1, Relaxed) | Sends one Increment command |
| Counter | An atomic shared by workers | A private u64 owned by the receiver |
| Synchronization | Atomic update of the count | Queue coordinates sender and receiver |
| When the worker returns | Increment complete | Command accepted, possibly still queued |
| Reading a final total | Join workers and load | Finish sends, drain the queue and read the owner's result |

For one number, choose the atomic. When several fields must change together, either lock them together or let one owner apply the changes. The histogram below shows both.

## 2. What does one increment cost?

**For a simple counter, use the atomic.** Sending one command per increment cost about 7.55 ns extra here, or 4.35× the time per completed increment.

| One producer, same final count | Work for each increment | ns per increment |
|---|---|---:|
| Direct relaxed atomic | One atomic add to the counter | 2.26 |
| Channel to an owner thread | Reserve and publish a queue slot, consume it, free the slot and increment a private counter | 9.80 |

Even an empty message requires the two threads to coordinate through shared queue metadata. The owner can keep its count in a register, but the handoff costs more than the add it replaces. If the queue fills, the sender can also block.

These are throughput costs. The sender and owner overlap, so 9.80 ns does not tell you how long an individual event waits. Multiple writers can change both costs through contention.

On this ARM64 Mac, each optimized run counted one million increments and verified the total. The bounded channel held 1,024 empty messages. The owner started before timing and joined once at the end. No per-event reply. Figures are medians of 11 runs, with ratios calculated before rounding.


## 3. One histogram, two designs

Four Mini-FDB workers report commit latency. A reader wants a consistent snapshot of the three buckets. The examples use one worker per sample for clarity.

Use disjoint buckets in milliseconds. Derive the total from the buckets so there is only one value to update per observation. This example runs both implementations against the same inputs.

```rust
use std::sync::{Arc, Mutex, mpsc};
use std::thread;

#[derive(Default, Clone, Copy, Debug, PartialEq)]
struct Histogram([u64; 3]);

impl Histogram {
    fn record(&mut self, ms: u64) {
        let i = match ms { 0..=1 => 0, 2..=10 => 1, _ => 2 };
        self.0[i] += 1;
    }
    fn total(&self) -> u64 { self.0.iter().sum() }
}

let samples = [1, 2, 10, 11];
let expected = Histogram([1, 2, 1]);

// Shared state. Copy all buckets under one lock.
let shared = Arc::new(Mutex::new(Histogram::default()));
let mut workers = Vec::new();
for ms in samples {
    let h = Arc::clone(&shared);
    workers.push(thread::spawn(move || h.lock().unwrap().record(ms)));
}
for w in workers { w.join().unwrap(); }
let snapshot = *shared.lock().unwrap();
assert_eq!(snapshot, expected);

// Message passing. Only the receiver touches the histogram.
enum Command {
    Record(u64),
    Snapshot(mpsc::Sender<Histogram>),
}
let (tx, rx) = mpsc::sync_channel(16);
let owner = thread::spawn(move || {
    let mut h = Histogram::default();
    for cmd in rx {
        match cmd {
            Command::Record(ms) => h.record(ms),
            Command::Snapshot(reply) => { let _ = reply.send(h); }
        }
    }
    h
});
thread::scope(|s| {
    for ms in samples {
        let tx = tx.clone();
        s.spawn(move || tx.send(Command::Record(ms)).unwrap());
    }
});
let (reply, result) = mpsc::channel();
tx.send(Command::Snapshot(reply)).unwrap();
let snapshot = result.recv().unwrap();
assert_eq!(snapshot, expected);
assert_eq!(snapshot.total(), 4);
drop(tx); // Last sender gone. Receiver drains the queue and exits.
assert_eq!(owner.join().unwrap(), expected);
```

The tiny threads illustrate ownership. In a service, reuse existing workers.

**Where is the shared counter?** It can be a plain u64 in the receiver loop. Replace Record(ms) with Increment and reply with the count. Workers share a way to request changes. The channel coordinates concurrent senders internally.


## 4. When is a write visible?

Under the mutex, record finishes before unlock. The next lock holder sees the update. Copy the histogram under the lock and compute reports after releasing it.

A successful buffered send means the queue accepted the sample. The owner might still be processing earlier samples. Snapshot returns the state at its position in the queue. Here the scope waits for every send to finish before requesting a snapshot, so all four observations are included. During live traffic a racing sample can land on either side of the request.

This distinction matters for Mini-FDB. If a commit API promises a completed transaction, enqueueing a commit command alone cannot satisfy that promise. Reply after the engine reaches the promised commit point.

### Which would I use?

For the request count, use a relaxed atomic. For a small histogram, start with a mutex and take the snapshot under the same lock. If one worker already owns the reporting logic, send it observations and put snapshot requests on the same queue.

To check either design, feed it the same four samples and verify the final buckets are [1, 2, 1]. Wait for all four updates before comparing. The example above does this without sleeps.

Next read · [Stackful vs. stackless coroutines](./06-stackful-vs-stackless.md) follows a suspended socket read from Rust to the kernel and back.

## Actors in Rust · What does Tokio do?

### Why use an actor for a connection?

A timeout and a network response can both arrive for request 42. Only one should complete it. Let one task own the pending request and handle events one at a time. Whichever event it processes first clears the request. The late event finds nothing to complete.

A counter gains little from a queue. Here the events already arrive independently, and the owner gives them one place to resolve the race. A mailbox still adds a handoff. This example feeds events in a known order so you can see what the owner does.

### How do I read while let Some(event) = rx.recv().await?

| Piece | Comes from | Meaning |
|---|---|---|
| `rx` | Programmer’s choice | Short for receiver. Its partner is `tx`, the sender. No relation to RxJS. |
| `mpsc::Receiver<Event>` | Tokio in this example | Many producers can send events. One consumer receives them. The import tells you which channel you have. |
| `rx.recv()` | Tokio | Returns a future for the next event. The standard library channel in section 3 instead blocks the calling thread when empty. |
| `.await` | Rust | Polls that future. If ready, continue inline. If pending, suspend this task so the runtime can run other work. |
| `while let Some(event)` | Rust | Handle each value. Exit on None once all senders are gone and the queue is drained. |

### Does async fn create a thread?

Calling `run(rx)` constructs a future. Its body begins when polled. Rust generates the state machine that remembers local variables across suspension. Tokio supplies the runtime that polls tasks. Here `tokio::spawn` schedules a task and `#[tokio::main]` starts a runtime. Both tasks share one OS thread in this demo.

### Is match the actor pattern?

`match` is Rust syntax for choosing a branch. The actor pattern comes from one owner processing messages sequentially. The handler below has no await inside it, so the owner finishes updating the request before receiving another event.

### Try both event orders

In a Cargo project run `cargo add tokio --features rt,macros,sync`, put this in `src/main.rs` and run `cargo run`.

```rust,ignore
use tokio::sync::mpsc;

enum Event { Response(u64), Timeout(u64) }

async fn run(mut rx: mpsc::Receiver<Event>) -> Vec<&'static str> {
    let mut pending = Some(42); // one outstanding request
    let mut outcomes = Vec::new();
    while let Some(event) = rx.recv().await {
        let (id, outcome) = match event {
            Event::Response(id) => (id, "completed"),
            Event::Timeout(id) => (id, "timed out"),
        };
        if pending == Some(id) {
            pending = None;
            outcomes.push(outcome);
        }
    }
    outcomes
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let (tx, rx) = mpsc::channel(8);
    let task = tokio::spawn(run(rx));
    tx.send(Event::Timeout(42)).await.unwrap();
    tx.send(Event::Response(42)).await.unwrap();
    drop(tx);
    assert_eq!(task.await.unwrap(), ["timed out"]);
}
```

Swap the two sends and change the expected result to `["completed"]`. Removing `drop(tx)` would leave the actor waiting for more events while main waits for the actor to finish.

### Does every event need a mailbox?

No. A connection task can use `tokio::select!` to wait directly on a cancellation-safe socket read, a timer and a request channel. The selected handler runs in the same task. That avoids forwarding each socket event through a second task. Check cancellation safety because the other pending branches may be dropped.

[The Rust await expression](https://doc.rust-lang.org/reference/expressions/await-expr.html) · [Tokio channels](https://tokio.rs/tokio/tutorial/channels) · [Tokio select](https://tokio.rs/tokio/tutorial/select)

## Rust reference

### Why nest Arc and Mutex?

Arc keeps the allocation alive for independent workers. Mutex lets one worker at a time change the data inside. In the histogram loop, Arc::clone creates a handle to the same histogram. Moving that handle into a thread leaves the original available for the next worker.

For a Vec, move it if one worker needs it. If several workers only read, borrow a slice in a thread scope or give each worker an Arc handle. For parallel writes to separate ranges, chunks_mut gives each worker a disjoint slice. If everyone pushes into the same Vec, protect it with a mutex.

## Inside the channel

### Why does sending an increment cost more?

On the tested Mac, the direct update compiled to an LDADD instruction for the atomic add. The channel must coordinate two threads even when the command carries no data. The sender announces that an item is ready, and the receiver signals when the space can be reused. Those shared updates are the extra work.

### How does a ring buffer know a slot is safe?

Picture three slots holding 10, 20 and 30. The writer wants to put 40 in slot zero. It has to wait or report Full until the reader takes 10 and publishes its new head. Once 40 is written, the next three reads return 20, 30 and 40.

In a single-producer ring, only the producer advances tail. It can read its own position with Relaxed or keep a private copy, as rtrb does. The consumer needs an Acquire load of the published tail to see the payload written before the producer’s Release store. The head works in reverse to protect reuse.

Read [rtrb push](https://docs.rs/rtrb/0.4.1/src/rtrb/lib.rs.html#346-357) and [pop](https://docs.rs/rtrb/0.4.1/src/rtrb/lib.rs.html#592-603) side by side. The measurements in section 2 use Rust’s standard channel, which supports multiple producers.
