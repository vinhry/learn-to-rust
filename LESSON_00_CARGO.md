# Lesson 0: What Is Cargo, Why We Need It, and How to Install It

## 1) What Is Cargo?
Cargo is Rust's official build system and package manager.

In practice, Cargo helps you:
- create projects (`cargo new`)
- compile code (`cargo build`)
- run programs (`cargo run`)
- run tests (`cargo test`)
- manage external libraries ("dependencies") in `Cargo.toml`

## 2) Why Do We Need Cargo?
You can compile one file with `rustc`, but real projects quickly need more:
- multiple files/modules
- third-party crates
- reproducible dependency versions
- testing, linting, and release builds

Cargo gives a standard workflow shared by almost every Rust project.
That means easier collaboration, cleaner project structure, and fewer setup mistakes.

## 3) Install Rust + Cargo (Official Way)
Install with `rustup` (official Rust toolchain installer). Installing Rust with `rustup` also installs Cargo.

### macOS / Linux
```bash
curl https://sh.rustup.rs -sSf | sh
```

### Windows
Download and run:
- `rustup-init.exe` from https://win.rustup.rs/

After install, restart terminal and verify:
```bash
rustc --version
cargo --version
rustup --version
```

Optional update to latest stable:
```bash
rustup update stable
rustup default stable
```

## 4) Your First Cargo Project
Create project:
```bash
cargo new hello_cargo
cd hello_cargo
```

`src/main.rs`:
```rust
fn main() {
    println!("Hello from Cargo!");
}
```

Run:
```bash
cargo run
```

Expected output:
```text
Hello from Cargo!
```

## 5) Commands You Should Memorize First
- `cargo new <name>`: create project
- `cargo run`: build + run
- `cargo check`: fast compile-check (no executable)
- `cargo test`: run tests
- `cargo build --release`: optimized production build

## 6) Practice Tasks
1. Create a new Cargo project named `my_intro`.
2. Change output text to include your name.
3. Run with `cargo run`.
4. Run `cargo check` and explain how it differs from `cargo run`.

## 7) Official References
- Rust Book: Hello Cargo: https://doc.rust-lang.org/book/ch01-03-hello-cargo.html
- Cargo Book: Installation: https://doc.rust-lang.org/cargo/getting-started/installation.html
- Rust Install page: https://www.rust-lang.org/tools/install
