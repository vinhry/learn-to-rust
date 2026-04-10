# Lesson 4: Error Handling (`Result`, `Option`, `?`)

## 1) Goal
Handle failures safely and clearly without crashing unexpectedly.

## 2) Key Concepts
- `Result<T, E>` for recoverable errors.
- `Option<T>` for optional values.
- `?` propagates errors to caller.
- `panic!` is for unrecoverable bugs, not normal failures.

## 3) Real Code Example (Safe Division + Parsing)
```rust
fn parse_num(input: &str) -> Result<f64, String> {
    input
        .parse::<f64>()
        .map_err(|_| format!("Invalid number: {input}"))
}

fn safe_divide(a: &str, b: &str) -> Result<f64, String> {
    let left = parse_num(a)?;
    let right = parse_num(b)?;

    if right == 0.0 {
        return Err("Division by zero".to_string());
    }

    Ok(left / right)
}

fn main() {
    match safe_divide("42", "2") {
        Ok(value) => println!("value={value}"),
        Err(err) => eprintln!("error={err}"),
    }
}
```

## 4) Commands To Run
```bash
cargo run --example 03_result_error_handling -- 42 2
cargo run --example 03_result_error_handling -- 10 0
```

## 5) Common Beginner Mistakes
- Overusing `unwrap()` in user-facing code.
- Returning vague error messages.
- Mixing `Option` and `Result` without clear meaning.

## 6) Practice Tasks
1. Return custom error enum instead of `String`.
2. Add function to read two numbers from a file.
3. Display user-friendly and debug-friendly error outputs.

## 7) Official References
- https://doc.rust-lang.org/book/ch09-00-error-handling.html
- https://doc.rust-lang.org/std/result/
- https://doc.rust-lang.org/std/option/
