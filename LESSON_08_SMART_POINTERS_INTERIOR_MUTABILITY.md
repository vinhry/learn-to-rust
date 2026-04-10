# Lesson 8: Smart Pointers and Interior Mutability

## 1) Goal
Use advanced ownership tools for shared data structures and controlled mutation.

## 2) Key Concepts
- `Box<T>` for heap allocation.
- `Rc<T>` for shared ownership (single-thread).
- `RefCell<T>` for runtime borrow checks (single-thread).
- `Arc<T>` + `Mutex<T>` for shared mutable state across threads.

## 3) Real Code Example
```rust
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug)]
struct Node {
    value: i32,
    children: Vec<Rc<RefCell<Node>>>,
}

fn main() {
    let root = Rc::new(RefCell::new(Node {
        value: 1,
        children: vec![],
    }));

    let child = Rc::new(RefCell::new(Node {
        value: 2,
        children: vec![],
    }));

    root.borrow_mut().children.push(Rc::clone(&child));
    child.borrow_mut().value = 20;

    println!("root={:?}", root.borrow());
}
```

## 4) Commands To Run
```bash
cargo run --example 08_smart_pointers
```

## 5) Common Beginner Mistakes
- Using `Rc<RefCell<T>>` everywhere instead of designing ownership first.
- Holding `RefCell` borrows too long.
- Using `Rc` in multi-threaded code (use `Arc` instead).

## 6) Practice Tasks
1. Add a second child node.
2. Traverse and print all child values.
3. Build thread-safe counter with `Arc<Mutex<i32>>`.

## 7) Official References
- https://doc.rust-lang.org/book/ch15-00-smart-pointers.html
- https://doc.rust-lang.org/book/ch15-04-rc.html
- https://doc.rust-lang.org/book/ch15-05-interior-mutability.html
