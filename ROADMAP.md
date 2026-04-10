# Rust Learning Roadmap (0 -> Master)

## Stage 0: Absolute Zero - Cargo + Installation (1-2 days)
- Lesson file: [LESSON_00_CARGO.md](./LESSON_00_CARGO.md)
- Learn what Cargo is and why nearly all Rust projects use it
- Install Rust and Cargo with official `rustup` installer
- Verify with `rustc --version` and `cargo --version`
- Learn `cargo new`, `cargo run`, `cargo check`, `cargo test`
- Read:
  - Rust Book, Chapter 1.3 ("Hello, Cargo!")
  - Cargo Book, Installation
- Project:
  - run `examples/00_start_here.rs`
  - then run and modify `examples/01_hello_cli.rs`

## Stage 1: Core Syntax (1 week)
- Lesson file: [LESSON_01_CORE_SYNTAX.md](./LESSON_01_CORE_SYNTAX.md)
- Variables, mutability, shadowing
- Scalar/compound types, functions, control flow
- Project: CLI temperature and unit converter

## Stage 2: Ownership + Borrowing (1-2 weeks)
- Lesson file: [LESSON_02_OWNERSHIP_BORROWING.md](./LESSON_02_OWNERSHIP_BORROWING.md)
- Move semantics, references, mutable borrowing
- Slices, UTF-8 strings, memory safety model
- Project: text analyzer (word/line/char counter)

## Stage 3: Structs, Enums, Pattern Matching (1 week)
- Lesson file: [LESSON_03_STRUCTS_ENUMS_MATCH.md](./LESSON_03_STRUCTS_ENUMS_MATCH.md)
- Struct methods, enum variants, `match`, `if let`
- Project: command-driven task tracker

## Stage 4: Error Handling (1 week)
- Lesson file: [LESSON_04_ERROR_HANDLING.md](./LESSON_04_ERROR_HANDLING.md)
- `Result`, `Option`, `?`, recoverable vs unrecoverable errors
- Project: robust file parser with clear error messages

## Stage 5: Collections + Iterators (1 week)
- Lesson file: [LESSON_05_COLLECTIONS_ITERATORS.md](./LESSON_05_COLLECTIONS_ITERATORS.md)
- `Vec`, `HashMap`, iterators, closures
- Project: CSV-like data summarizer

## Stage 6: Modules, Crates, Tests (1 week)
- Lesson file: [LESSON_06_MODULES_CRATES_TESTS.md](./LESSON_06_MODULES_CRATES_TESTS.md)
- Module system, visibility, integration/unit tests, docs tests
- Project: split a CLI into clean modules + tests

## Stage 7: Traits, Generics, Lifetimes (2 weeks)
- Lesson file: [LESSON_07_TRAITS_GENERICS_LIFETIMES.md](./LESSON_07_TRAITS_GENERICS_LIFETIMES.md)
- Trait bounds, associated types, lifetime annotations
- Project: reusable in-memory cache library

## Stage 8: Smart Pointers + Interior Mutability (1 week)
- Lesson file: [LESSON_08_SMART_POINTERS_INTERIOR_MUTABILITY.md](./LESSON_08_SMART_POINTERS_INTERIOR_MUTABILITY.md)
- `Box`, `Rc`, `Arc`, `RefCell`, `Mutex`, ownership patterns
- Project: graph/tree structure with shared nodes

## Stage 9: Concurrency (2 weeks)
- Lesson file: [LESSON_09_CONCURRENCY_THREADS_CHANNELS.md](./LESSON_09_CONCURRENCY_THREADS_CHANNELS.md)
- Threads, channels, synchronization
- Intro async/await and runtime concepts
- Project: concurrent file indexer

## Stage 10: Async Rust + Networking (2 weeks)
- Lesson file: [LESSON_10_ASYNC_NETWORKING.md](./LESSON_10_ASYNC_NETWORKING.md)
- Async I/O, structured error handling in services
- Project: mini HTTP API (stable, maintained crates only)

## Stage 11: Advanced Rust (2-3 weeks)
- Lesson file: [LESSON_11_ADVANCED_RUST.md](./LESSON_11_ADVANCED_RUST.md)
- Macros, unsafe Rust boundaries, FFI basics
- Profiling, benchmarking, zero-cost abstractions
- Project: performance-focused parser or memory-sensitive service

## Stage 12: Production Mastery (ongoing)
- Lesson file: [LESSON_12_PRODUCTION_MASTERY.md](./LESSON_12_PRODUCTION_MASTERY.md)
- Logging, config management, CI, release automation
- Security checks, dependency audits, observability
- Capstone: production-ready CLI or backend service

## Daily Routine (Recommended)
1. 20 min theory (book/docs)
2. 60 min coding
3. 20 min debugging/refactor
4. 20 min exercises/notes

## How We Will Learn Together
- Every lesson includes:
  - Plain-English explanation
  - Runnable code
  - Practice tasks
  - Review checklist
- We will keep examples on stable Rust and avoid deprecated dependencies.
- Full lesson index: [LESSONS.md](./LESSONS.md)
