# Lesson 12: Production Mastery

## 1) Goal
Turn Rust code into reliable production software with testing, observability, and automation.

## 2) Key Concepts
- Strong CI checks prevent regressions.
- Structured logs and metrics improve debugging.
- Security and dependency hygiene are ongoing work.
- Release process should be automated and repeatable.

## 3) Real Code Example (Basic Config + Startup Validation)
```rust
use std::env;

#[derive(Debug)]
struct Config {
    port: u16,
}

impl Config {
    fn from_env() -> Result<Self, String> {
        let raw = env::var("APP_PORT").unwrap_or_else(|_| "8080".to_string());
        let port = raw.parse::<u16>().map_err(|_| format!("Invalid APP_PORT: {raw}"))?;
        Ok(Self { port })
    }
}

fn main() {
    match Config::from_env() {
        Ok(cfg) => println!("Starting service on port {}", cfg.port),
        Err(err) => {
            eprintln!("Config error: {err}");
            std::process::exit(1);
        }
    }
}
```

## 4) Commands To Run
```bash
APP_PORT=9000 cargo run
cargo test
cargo clippy -- -D warnings
```

## 5) Common Beginner Mistakes
- Skipping CI for formatting/lints/tests.
- Logging too little context when errors happen.
- Not pinning or auditing dependencies.

## 6) Practice Tasks
1. Add `RUST_LOG`-style log level env parsing.
2. Add health-check endpoint to your service project.
3. Add CI workflow: fmt + clippy + test + build.

## 7) Official References
- https://doc.rust-lang.org/book/ch14-00-more-about-cargo.html
- https://doc.rust-lang.org/cargo/guide/continuous-integration.html
- https://doc.rust-lang.org/cargo/commands/cargo-audit.html
