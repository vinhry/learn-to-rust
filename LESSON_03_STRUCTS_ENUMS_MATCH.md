# Lesson 3: Structs, Enums, and Pattern Matching

## 1) Goal
Model real data with structs/enums and control behavior with pattern matching.

## 2) Key Concepts
- `struct` groups related fields.
- `enum` models one-of-many states.
- `match` handles all enum cases explicitly.
- `if let` is concise for one-match cases.

## 3) Real Code Example (Task Tracker Core)
```rust
#[derive(Debug)]
enum Status {
    Todo,
    InProgress,
    Done,
}

#[derive(Debug)]
struct Task {
    id: u32,
    title: String,
    status: Status,
}

fn print_task(task: &Task) {
    let label = match task.status {
        Status::Todo => "TODO",
        Status::InProgress => "IN_PROGRESS",
        Status::Done => "DONE",
    };

    println!("[{}] {} - {}", task.id, task.title, label);
}

fn main() {
    let tasks = vec![
        Task { id: 1, title: "Learn struct".to_string(), status: Status::Done },
        Task { id: 2, title: "Learn enum".to_string(), status: Status::InProgress },
        Task { id: 3, title: "Practice match".to_string(), status: Status::Todo },
    ];

    for task in &tasks {
        print_task(task);
    }
}
```

## 4) Commands To Run
```bash
cargo run --example 03_structs_enums
```

## 5) Common Beginner Mistakes
- Forgetting a `match` arm.
- Storing too many optional fields in a struct when an enum is better.
- Using strings instead of enum variants for state.

## 6) Practice Tasks
1. Add `Blocked` status.
2. Add method `is_done(&self) -> bool`.
3. Filter and print only incomplete tasks.

## 7) Official References
- https://doc.rust-lang.org/book/ch05-00-structs.html
- https://doc.rust-lang.org/book/ch06-00-enums.html
- https://doc.rust-lang.org/book/ch06-02-match.html
