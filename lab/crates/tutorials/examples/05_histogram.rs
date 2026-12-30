//! Runnable example from `docs/05-shared-state-vs-message-passing.md` (Section 3).
//! Compares shared-state (`Arc<Mutex<Histogram>>`) vs. message-passing (`mpsc::sync_channel`).
//!
//! Run from repo root:
//!   cargo run --example 05_histogram

use std::sync::{Arc, Mutex, mpsc};
use std::thread;

#[derive(Default, Clone, Copy, Debug, PartialEq)]
struct Histogram([u64; 3]);

impl Histogram {
    fn record(&mut self, ms: u64) {
        let i = match ms {
            0..=1 => 0,
            2..=10 => 1,
            _ => 2,
        };
        self.0[i] += 1;
    }

    fn total(&self) -> u64 {
        self.0.iter().sum()
    }
}

fn main() {
    let samples = [1, 2, 10, 11];
    let expected = Histogram([1, 2, 1]);

    // 1. Shared state: copy all buckets under one lock.
    let shared = Arc::new(Mutex::new(Histogram::default()));
    let mut workers = Vec::new();
    for ms in samples {
        let h = Arc::clone(&shared);
        workers.push(thread::spawn(move || h.lock().unwrap().record(ms)));
    }
    for w in workers {
        w.join().unwrap();
    }
    let snapshot_shared = *shared.lock().unwrap();
    assert_eq!(snapshot_shared, expected);
    println!("Shared-state snapshot:    {snapshot_shared:?} (total={})", snapshot_shared.total());

    // 2. Message passing: only the receiver thread touches the histogram.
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
                Command::Snapshot(reply) => {
                    let _ = reply.send(h);
                }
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
    let snapshot_actor = result.recv().unwrap();
    assert_eq!(snapshot_actor, expected);
    assert_eq!(snapshot_actor.total(), 4);
    drop(tx); // Last sender gone -> receiver drains the queue and exits.
    assert_eq!(owner.join().unwrap(), expected);
    println!("Message-passing snapshot: {snapshot_actor:?} (total={})", snapshot_actor.total());
}
