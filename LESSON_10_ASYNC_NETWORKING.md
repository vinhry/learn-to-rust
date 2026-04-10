# Lesson 10: Async Rust and Networking

## 1) Goal
Understand async I/O architecture and build a minimal network service.

## 2) Key Concepts
- Async is best for high-I/O workloads.
- `async`/`await` needs an executor/runtime.
- For modern production async, use maintained runtime crates.
- Keep business logic separate from transport layer.

## 3) Real Code Example (Tokio TCP Echo)
`Cargo.toml` dependency:
```toml
[dependencies]
tokio = { version = "1", features = ["macros", "rt-multi-thread", "net", "io-util"] }
```

`src/main.rs`:
```rust
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:7000").await?;
    loop {
        let (mut socket, _) = listener.accept().await?;
        tokio::spawn(async move {
            let mut buf = [0_u8; 1024];
            match socket.read(&mut buf).await {
                Ok(n) if n > 0 => {
                    let _ = socket.write_all(&buf[..n]).await;
                }
                _ => {}
            }
        });
    }
}
```

## 4) Commands To Run
```bash
cargo add tokio --features macros,rt-multi-thread,net,io-util
cargo run
```

## 5) Common Beginner Mistakes
- Blocking inside async tasks.
- Spawning too many unbounded tasks.
- Putting all logic in handler functions.

## 6) Practice Tasks
1. Handle multiple client messages per connection.
2. Add line-based protocol.
3. Add timeout and basic error logging.

## 7) Official References
- https://rust-lang.github.io/async-book/
- https://tokio.rs/
- https://doc.rust-lang.org/book/ch20-00-final-project-a-web-server.html
