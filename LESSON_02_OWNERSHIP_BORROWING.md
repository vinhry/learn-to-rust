# Lesson 2: Ownership and Borrowing

## 1) Goal
Understand Rust's memory safety model: ownership, references, borrowing, and slices.

## 2) Key Concepts
- Each value has a single owner.
- Moves transfer ownership.
- Borrowing (`&T`, `&mut T`) allows temporary access.
- Slices (`&str`, `&[T]`) provide views into data.

## 3) Real Code Example (Text Analyzer)
```rust
fn analyze_text(text: &str) -> (usize, usize, usize) {
    let line_count = text.lines().count();
    let word_count = text.split_whitespace().count();
    let char_count = text.chars().count();
    (line_count, word_count, char_count)
}

fn uppercase_in_place(value: &mut String) {
    *value = value.to_uppercase();
}

fn main() {
    let mut text = String::from("Rust is fast and safe.\nOwnership prevents bugs.");

    let (lines, words, chars) = analyze_text(&text);
    println!("lines={lines}, words={words}, chars={chars}");

    uppercase_in_place(&mut text);
    println!("uppercase: {text}");
}
```

## 4) Commands To Run
```bash
cargo run --example 02_ownership_and_borrowing
```

## 5) Common Beginner Mistakes
- Creating two mutable borrows at once.
- Using a value after move.
- Assuming `String` and `&str` are interchangeable.

## 6) Practice Tasks
1. Add sentence count (`.` `!` `?`).
2. Return longest word as `&str`.
3. Accept input from command-line args.

## 7) Official References
- https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html
- https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html
- https://doc.rust-lang.org/book/ch04-03-slices.html
