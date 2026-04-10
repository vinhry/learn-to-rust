# Lesson 9: Concurrency (Threads, Channels, Synchronization)

## 1) Goal
Write safe concurrent Rust programs using threads, channels, and synchronization primitives.

## 2) Key Concepts
- `std::thread::spawn` creates threads.
- Channels (`std::sync::mpsc`) pass messages safely.
- `Mutex` guards shared mutable data.
- Rust's type system helps prevent data races.

## 3) Real Code Example (Thread + Channel)
```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();

    let producer = thread::spawn(move || {
        let nums = vec![1, 2, 3, 4, 5];
        for n in nums {
            tx.send(n * n).expect("send failed");
        }
    });

    let mut total = 0;
    for value in rx {
        total += value;
    }

    producer.join().expect("thread join failed");
    println!("sum of squares = {total}");
}
```

## 4) Commands To Run
```bash
cargo run --example 09_concurrency_channels
```

## 5) Common Beginner Mistakes
- Sharing mutable data without synchronization.
- Holding locks longer than necessary.
- Forgetting to join threads where needed.

## 6) Practice Tasks
1. Add two producer threads.
2. Send structured messages (`enum`) instead of integers.
3. Add graceful shutdown signal.

## 7) Official References
- https://doc.rust-lang.org/book/ch16-00-concurrency.html
- https://doc.rust-lang.org/std/thread/
- https://doc.rust-lang.org/std/sync/mpsc/
