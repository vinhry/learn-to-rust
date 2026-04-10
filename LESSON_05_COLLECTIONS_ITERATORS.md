# Lesson 5: Collections and Iterators

## 1) Goal
Use `Vec`, `HashMap`, iterators, and closures to process data cleanly.

## 2) Key Concepts
- `Vec<T>` for ordered lists.
- `HashMap<K, V>` for key-value grouping/counting.
- Iterators enable expressive and efficient transformations.
- Closures (`|x| ...`) capture behavior inline.

## 3) Real Code Example (Word Frequency)
```rust
use std::collections::HashMap;

fn word_frequency(input: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();

    input
        .split_whitespace()
        .map(|w| w.to_lowercase())
        .for_each(|w| {
            let entry = counts.entry(w).or_insert(0);
            *entry += 1;
        });

    counts
}

fn main() {
    let text = "Rust rust ownership safety rust";
    let counts = word_frequency(text);

    let mut items: Vec<_> = counts.iter().collect();
    items.sort_by_key(|(word, _)| *word);

    for (word, count) in items {
        println!("{word}: {count}");
    }
}
```

## 4) Commands To Run
```bash
cargo run --example 05_collections_iterators
```

## 5) Common Beginner Mistakes
- Confusing `.iter()`, `.iter_mut()`, and `.into_iter()`.
- Trying to mutate while holding immutable references.
- Ignoring ownership when collecting iterator results.

## 6) Practice Tasks
1. Ignore punctuation.
2. Print top 3 most frequent words.
3. Convert to function that accepts file input.

## 7) Official References
- https://doc.rust-lang.org/book/ch08-01-vectors.html
- https://doc.rust-lang.org/book/ch08-03-hash-maps.html
- https://doc.rust-lang.org/book/ch13-02-iterators.html
