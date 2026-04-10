# Lesson 1: Core Syntax (Variables, Types, Functions, Control Flow)

## 1) Goal
Build comfort with basic Rust syntax so you can read and write small programs confidently.

## 2) Key Concepts
- Variables are immutable by default (`let`).
- Use `mut` for mutable variables.
- Shadowing allows reusing a variable name with a new value/type.
- Functions use explicit parameter types and return types.
- Control flow includes `if`, `loop`, `while`, and `for`.

## 3) Real Code Example (Temperature Converter CLI)
```rust
use std::env;

fn c_to_f(c: f64) -> f64 {
    (c * 9.0 / 5.0) + 32.0
}

fn f_to_c(f: f64) -> f64 {
    (f - 32.0) * 5.0 / 9.0
}

fn main() {
    // Usage:
    // cargo run --example 01_temp_converter -- c2f 100
    // cargo run --example 01_temp_converter -- f2c 212
    let args: Vec<String> = env::args().collect();

    if args.len() != 3 {
        eprintln!("Usage: {} <c2f|f2c> <value>", args[0]);
        std::process::exit(1);
    }

    let mode = &args[1];
    let value: f64 = match args[2].parse() {
        Ok(v) => v,
        Err(_) => {
            eprintln!("Invalid number: {}", args[2]);
            std::process::exit(2);
        }
    };

    let result = if mode == "c2f" {
        c_to_f(value)
    } else if mode == "f2c" {
        f_to_c(value)
    } else {
        eprintln!("Invalid mode: {mode}");
        std::process::exit(3);
    };

    println!("Result: {:.2}", result);
}
```

## 4) Commands To Run
```bash
cargo run --example 01_temp_converter -- c2f 100
cargo run --example 01_temp_converter -- f2c 212
```

## 5) Common Beginner Mistakes
- Forgetting `mut` when changing a variable.
- Mixing integer and float math accidentally.
- Comparing strings with wrong types.

## 6) Practice Tasks
1. Add `k2c` and `c2k` conversion modes.
2. Reject temperatures below absolute zero.
3. Print unit names in output.

## 7) Official References
- https://doc.rust-lang.org/book/ch03-01-variables-and-mutability.html
- https://doc.rust-lang.org/book/ch03-03-how-functions-work.html
- https://doc.rust-lang.org/book/ch03-05-control-flow.html
