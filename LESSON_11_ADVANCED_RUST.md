# Lesson 11: Advanced Rust (Macros, Unsafe Boundaries, Performance)

## 1) Goal
Learn advanced tools responsibly: macros, targeted `unsafe`, and performance measurement.

## 2) Key Concepts
- Use macros to reduce repetitive boilerplate.
- Keep `unsafe` minimal and well-encapsulated.
- Benchmark before optimizing.
- Prefer clear APIs around low-level internals.

## 3) Real Code Example (Simple Macro + Safe Wrapper)
```rust
macro_rules! make_pair {
    ($a:expr, $b:expr) => {
        ($a, $b)
    };
}

fn first_byte(s: &str) -> Option<u8> {
    // Safe API; no caller-visible unsafe required.
    s.as_bytes().first().copied()
}

fn main() {
    let p = make_pair!(10, 20);
    println!("pair = {:?}", p);

    let fb = first_byte("rust");
    println!("first byte = {:?}", fb);
}
```

## 4) Commands To Run
```bash
cargo run --example 11_advanced_macro
```

## 5) Common Beginner Mistakes
- Reaching for `unsafe` too early.
- Optimizing without profiling data.
- Writing macros that hide too much behavior.

## 6) Practice Tasks
1. Add `make_triplet!` macro.
2. Create benchmark plan for two implementations.
3. Document safety assumptions for any unsafe block.

## 7) Official References
- https://doc.rust-lang.org/book/ch20-05-macros.html
- https://doc.rust-lang.org/nomicon/
- https://nnethercote.github.io/perf-book/
