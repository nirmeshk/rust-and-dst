//! Runnable Tokio actor example from `docs/05-shared-state-vs-message-passing.md`.
//! Exercises both event orderings (Timeout-first vs. Response-first).
//!
//! Run from repo root:
//!   cargo run --example 05_tokio_actor

use tokio::sync::mpsc;

enum Event {
    Response(u64),
    Timeout(u64),
}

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
    // Order 1: Timeout wins, late Response is ignored
    let (tx, rx) = mpsc::channel(8);
    let task = tokio::spawn(run(rx));
    tx.send(Event::Timeout(42)).await.unwrap();
    tx.send(Event::Response(42)).await.unwrap();
    drop(tx);
    let outcomes1 = task.await.unwrap();
    assert_eq!(outcomes1, ["timed out"]);
    println!("Timeout-first outcomes:  {outcomes1:?}");

    // Order 2: Response wins, late Timeout is ignored
    let (tx, rx) = mpsc::channel(8);
    let task = tokio::spawn(run(rx));
    tx.send(Event::Response(42)).await.unwrap();
    tx.send(Event::Timeout(42)).await.unwrap();
    drop(tx);
    let outcomes2 = task.await.unwrap();
    assert_eq!(outcomes2, ["completed"]);
    println!("Response-first outcomes: {outcomes2:?}");
}
