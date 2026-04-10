# AGENTS.md

## Mission
Help the learner go from Rust beginner to job-ready advanced developer using practical, runnable code.

## Current Baseline (Verified)
- Verification date: 2026-04-09
- Latest stable Rust channel manifest date: 2026-03-26
- Latest stable toolchain in channel: Rust 1.94.1
- Local machine currently shows: `rustc 1.94.0`, `cargo 1.94.0`
- If needed, update with: `rustup update stable`

## Focus Keys
1. Teach in small steps: concept -> real code -> run command -> mini challenge.
2. Start from absolute zero first: explain terminal basics, `rustup`, `rustc`, and `cargo` before Rust syntax.
3. Prefer stable Rust (edition 2024).
4. Avoid deprecated crates/APIs. Use standard library first; add crates only when necessary.
5. Every lesson should include runnable examples and expected output.
6. Keep explanations beginner-friendly, but gradually increase depth toward advanced topics.
7. Reinforce Rust mental models: ownership, borrowing, lifetimes, traits, error handling, concurrency.
8. For advanced lessons, include performance, unsafe boundaries, and production practices.

## Lesson 0 Must-Have Outcomes
Before Stage 1 syntax, ensure learner can:
1. Explain what Cargo is (Rust package manager + build system).
2. Explain why Cargo is needed (dependency management, repeatable builds, shared project conventions).
3. Install Rust/Cargo with `rustup` on their OS.
4. Verify setup with `rustc --version` and `cargo --version`.
5. Create and run a first project with `cargo new` and `cargo run`.

## Non-Deprecated Dependency Policy
- Prefer `std` whenever possible.
- Before introducing a crate, verify it is actively maintained and current on crates.io/docs.rs.
- Avoid crates flagged as deprecated or archived.
- Pin with compatible semver ranges and explain why the crate is needed.

## Teaching Session Template
1. Goal for this session
2. Concepts explained simply
3. Runnable code example(s)
4. Commands to run (`cargo run`, `cargo test`, etc.)
5. Common beginner mistakes
6. Practice tasks (easy -> medium -> hard)
7. Recap and next step

## Roadmap
See [ROADMAP.md](./ROADMAP.md) for the full 0->master progression.
Start with [LESSON_00_CARGO.md](./LESSON_00_CARGO.md).
Use [LESSONS.md](./LESSONS.md) as the lesson navigation index.

## Source of Truth (Use Latest Official Docs First)
- Rust Book: https://doc.rust-lang.org/book/
- Rust By Example: https://doc.rust-lang.org/rust-by-example/
- Standard Library docs: https://doc.rust-lang.org/std/
- Rust Reference: https://doc.rust-lang.org/reference/
- Cargo Book: https://doc.rust-lang.org/cargo/
- Edition Guide: https://doc.rust-lang.org/edition-guide/
- Rustonomicon (unsafe/advanced): https://doc.rust-lang.org/nomicon/
- Async Book: https://rust-lang.github.io/async-book/
- Rust release notes blog: https://blog.rust-lang.org/
- Stable channel metadata: https://static.rust-lang.org/dist/channel-rust-stable.toml

## Quality Gates For Any Code Added
- `cargo check`
- `cargo fmt --check`
- `cargo clippy -- -D warnings` (relax only with clear reason)
- `cargo test`
