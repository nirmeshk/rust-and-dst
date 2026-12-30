//! Runnable stackless coroutine examples from `docs/06-stackful-vs-stackless.md`.
//!
//! Run from repo root:
//!   cargo run --example 06_stackless_chain

use std::io;
use std::task::Poll::{self, Pending, Ready};

use tokio::io::{AsyncBufRead, AsyncBufReadExt};

// Part 1: Minimal hand-rolled stackless state machine (Section 3)
struct Bar {
    y: u32,
}

impl Bar {
    fn resume(&self, read: Option<u32>) -> Poll<u32> {
        match read {
            None => Pending,
            Some(b) => Ready(self.y + b),
        }
    }
}

// Part 2: Real Tokio async call chain with `.await?` (Section 5)
fn parse_number(line: &str) -> io::Result<u32> {
    line.trim()
        .parse()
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
    let manual = Bar { y: 20 };
    assert_eq!(manual.resume(None), Pending);
    assert_eq!(manual.resume(Some(30)), Ready(50));
    println!("Manual Bar state machine: Pending -> Ready(50)");

    let mut good = &b"30\n"[..];
    let sum = foo(&mut good).await?;
    assert_eq!(sum, 60);
    println!("Async chain on \"30\\n\":   Ok({sum})");

    let mut bad = &b"oops\n"[..];
    let err = foo(&mut bad).await.unwrap_err();
    assert_eq!(err.kind(), io::ErrorKind::InvalidData);
    println!("Async chain on \"oops\\n\": Err({:?})", err.kind());

    Ok(())
}
