use std::env;

fn main() {
    // Usage: cargo run --example 01_hello_cli -- Alice
    let name = env::args()
        .nth(1)
        .unwrap_or_else(|| "Rust Learner".to_string());
    println!("Hello, {name}! Welcome to Rust.");
}
