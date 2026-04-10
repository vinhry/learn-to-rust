# Lesson 6: Modules, Crates, and Tests

## 1) Goal
Organize Rust projects and validate behavior with tests.

## 2) Key Concepts
- Modules split code into logical units.
- `pub` controls visibility.
- Unit tests live near code; integration tests live in `tests/`.
- `cargo test` is a daily habit.

## 3) Real Code Example (Library + Unit Test)
`src/lib.rs`
```rust
pub fn is_even(n: i32) -> bool {
    n % 2 == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_even() {
        assert!(is_even(4));
        assert!(!is_even(5));
    }
}
```

`src/main.rs`
```rust
fn main() {
    println!("6 is even? {}", beginner001::is_even(6));
}
```

## 4) Commands To Run
```bash
cargo test
cargo run
```

## 5) Common Beginner Mistakes
- Forgetting `pub` when cross-module access is needed.
- Writing tests only for success cases.
- Skipping edge cases (`0`, empty input, invalid input).

## 6) Practice Tasks
1. Add `is_odd`.
2. Add integration test in `tests/math_tests.rs`.
3. Add doc comment with runnable example.

## 7) Official References
- https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html
- https://doc.rust-lang.org/book/ch11-00-testing.html
- https://doc.rust-lang.org/cargo/reference/manifest.html
