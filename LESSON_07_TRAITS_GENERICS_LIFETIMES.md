# Lesson 7: Traits, Generics, and Lifetimes

## 1) Goal
Write reusable, type-safe abstractions and understand lifetime annotations when references outlive local scopes.

## 2) Key Concepts
- Traits define shared behavior.
- Generics reduce duplication across types.
- Trait bounds constrain generic types.
- Lifetimes describe how long references are valid.

## 3) Real Code Example
```rust
trait Summary {
    fn summary(&self) -> String;
}

struct Article {
    title: String,
    author: String,
}

impl Summary for Article {
    fn summary(&self) -> String {
        format!("{} by {}", self.title, self.author)
    }
}

fn print_summary<T: Summary>(item: &T) {
    println!("{}", item.summary());
}

fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    let article = Article {
        title: "Ownership in Practice".to_string(),
        author: "Rust Learner".to_string(),
    };

    print_summary(&article);

    let a = "memory";
    let b = "safety";
    println!("longest = {}", longest(a, b));
}
```

## 4) Commands To Run
```bash
cargo run --example 07_traits_generics_lifetimes
```

## 5) Common Beginner Mistakes
- Adding lifetimes when ownership would be simpler.
- Using concrete types where a generic bound is better.
- Forgetting that lifetimes do not change runtime behavior.

## 6) Practice Tasks
1. Add another struct implementing `Summary`.
2. Write generic `max_item<T: Ord>` for slices.
3. Replace one `String` field with `&str` and handle lifetimes.

## 7) Official References
- https://doc.rust-lang.org/book/ch10-00-generics.html
- https://doc.rust-lang.org/book/ch10-02-traits.html
- https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html
