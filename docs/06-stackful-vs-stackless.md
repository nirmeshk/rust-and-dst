# 06 — Stackful vs. stackless coroutines

[Back to shared state vs. message passing](./05-shared-state-vs-message-passing.md)

**If a socket has no data and the worker goes off to do something else, where does the unfinished function live?** Follow one read, from the caller down to the kernel and back.

## 1. Stop halfway through a call

Imagine the socket will eventually supply the number 30. The first two numbers are already available. This is pseudocode.

```text
foo(x):
    a = bar(20)
    return x + a

bar(y):
    b = baz()
    return y + b

baz():
    return read_number(socket)   // no data yet

foo(10)
```

Only the read is waiting on I/O. The rest of the computation is unfinished arithmetic. At the pause, you could write the outstanding work on a sticky note.

1. Finish reading a number.
2. Add 20 to whatever comes back. This is where bar resumes.
3. Add 10 to that result. This is where foo resumes.

When 30 arrives, baz returns 30, bar returns 50, and foo returns 60. Both coroutine models must remember those same steps.

## 2. Stackful · preserve the calls

Think of each call as leaving a bookmark at the instruction after its child returns. The caller's live local variables and its return path are part of the logical stack. With a stackful coroutine, the runtime can suspend the whole chain down inside the read. Neither foo nor bar needs special suspension syntax.

**Java Loom** is stackful. For a supported blocking socket read, the JVM can unmount the virtual thread from its carrier OS thread. The suspended Java frames live in heap-managed stack chunks. Later the JVM can mount the virtual thread on an available carrier and continue the read. A virtual thread does not need a permanently reserved OS thread.

## 3. Stackless · preserve the next steps

Imagine turning one unfinished function into an object. Here is the part of bar that handles the result. We pass in a simulated socket result so you can see exactly what survives the first call.

```rust
use std::task::Poll::{self, Pending, Ready};

struct Bar { y: u32 }

impl Bar {
    fn resume(&self, read: Option<u32>) -> Poll<u32> {
        match read {
            None => Pending,
            Some(b) => Ready(self.y + b),
        }
    }
}

let bar = Bar { y: 20 };
assert_eq!(bar.resume(None), Pending);
assert_eq!(bar.resume(Some(30)), Ready(50));
```

The first call returns normally. Its machine stack frame is gone. The object still holds 20. There is only one waiting point here. With several, the object also needs to remember which step comes next.

Rust generates this kind of state machine for an async function. In the real chain, the parent holds the child future it is awaiting. One task can contain the entire chain. No separate task or heap allocation is required per call.

| Moment | What the worker does |
|---|---|
| First poll | Poll foo, which polls bar, which polls baz, which tries the read. |
| No bytes | The read arranges a wakeup. Pending returns through baz, bar and foo to the executor. |
| While waiting | The executor retains the outer future. The worker can run something else. |
| Next poll, data ready | Poll foo again. The nested futures resume their saved steps. The read produces 30 and the additions produce 50 and 60. |

Stackless code still uses a normal stack while running. It can give that stack back when suspended. The compiler may optimize away constants and combine states.

## 4. How does socket 17 wake the right task?

Suppose the runtime assigns **registration 42** to socket 17. The kernel does not invent 42. The runtime puts it in the registration. Simplified Linux pseudocode, with one reader and error handling omitted.

```cpp
epoll_event ev{};
ev.events = EPOLLIN;
ev.data.u64 = 42;
epoll_ctl(epfd, EPOLL_CTL_ADD, 17, &ev);
```

When a task wants to read, the runtime associates its waker with the registration. A waker is a handle that can arrange another poll of the task. This is the logical association while suspended.

```text
registration[42].reader = waker_for_task_7
```

Later the I/O driver gets a batch of ready sockets.

```cpp
epoll_event events[64];
int n = epoll_wait(epfd, events, 64, -1);
for (int i = 0; i < n; ++i) {
    auto id = events[i].data.u64;   // 42
    registrations[id].reader.wake();
}
```

**42 identifies the socket registration. Task 7 is the current waiter.** The executor polls task 7 again and the read retries. Readiness can be stale, so another Pending is possible. Production runtimes coordinate waker registration with readiness checks to avoid losing an event and guard against stale IDs after close. This example illustrates the relationship, not Tokio's exact data layout. macOS uses kqueue instead of epoll.

## 5. Does the entire Rust call chain need to be async?

Only the parts that need to suspend. Work backward from the read.

| Function | What it does | How to write it |
|---|---|---|
| read_number | Waits for bytes | async fn |
| parse_number | Parses bytes already in memory | Ordinary fn returning Result |
| bar and foo | Need a child result before adding | async fn with .await? |
| main | Starts the executor and runs foo | Here, use Tokio's main macro |

A synchronous function may also return a future for someone else to await. Calling an async function constructs its future. It does not create a thread or start a new task. A synchronous entry point can drive the outer future with a runtime. Avoid starting a nested runtime inside an async handler.

### Run the whole chain

In a new Cargo project, run `cargo add tokio --features rt,macros,io-util`. Save this example as `src/main.rs` and run `cargo run`. The in-memory reader keeps the example deterministic. It can complete immediately. Replace it with a buffered network stream to use the same code with a socket.

```rust,ignore
use std::io;
use tokio::io::{AsyncBufRead, AsyncBufReadExt};

fn parse_number(line: &str) -> io::Result<u32> {
    line.trim().parse()
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

async fn read_number(r: &mut (impl AsyncBufRead + Unpin)) -> io::Result<u32> {
    let mut line = String::new();
    if r.read_line(&mut line).await? == 0 {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    parse_number(&line)
}

async fn bar(r: &mut (impl AsyncBufRead + Unpin)) -> io::Result<u32> {
    let b = read_number(r).await?;
    b.checked_add(20).ok_or(io::ErrorKind::InvalidData.into())
}

async fn foo(r: &mut (impl AsyncBufRead + Unpin)) -> io::Result<u32> {
    let a = bar(r).await?;
    a.checked_add(10).ok_or(io::ErrorKind::InvalidData.into())
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> io::Result<()> {
    let mut good = &b"30\n"[..];
    assert_eq!(foo(&mut good).await?, 60);

    let mut bad = &b"oops\n"[..];
    let err = foo(&mut bad).await.unwrap_err();
    assert_eq!(err.kind(), io::ErrorKind::InvalidData);
    Ok(())
}
```

### Read .await? from left to right

- `bar(r)` creates a future.
- `.await` drives it to completion, suspending if necessary. The result here is `io::Result<u32>`.
- `?` extracts the number on success. On error it returns early from foo, converting the error if needed.

For bad input, parse_number converts the parse failure to InvalidData. Neither addition runs. The caller uses `.await` without `?` because it wants to inspect the error. In application code, use a match where you can recover or add context.

### When should I spawn?

Use direct awaits for dependent steps. Two consecutive awaits run in sequence. For independent operations that can make progress together in one task, consider `tokio::try_join!`. For an independently scheduled task, use `tokio::spawn`. Awaiting its handle adds a second failure layer, such as a task panic or cancellation. A normal function called inside async code still runs on the worker, so move long blocking calls to a blocking pool.

### Further reading

[Simon Tatham on coroutines in C](https://www.chiark.greenend.org.uk/~sgtatham/coroutines.html) · [OpenJDK virtual threads](https://openjdk.org/jeps/444) · [Rust await expressions](https://doc.rust-lang.org/reference/expressions/await-expr.html) · [Tokio async internals](https://tokio.rs/tokio/tutorial/async) · [Linux epoll_wait](https://man7.org/linux/man-pages/man2/epoll_wait.2.html)
