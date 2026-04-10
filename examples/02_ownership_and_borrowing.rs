fn main() {
    let mut message = String::from("rust");

    // Immutable borrow: read-only access.
    print_read_only(&message);

    // Mutable borrow: can modify the value.
    make_uppercase(&mut message);
    println!("After mutation: {message}");

    // Move ownership into a function.
    let moved_message = message;
    consume_and_return(moved_message);

    // message is no longer valid here because ownership moved.
}

fn print_read_only(value: &str) {
    println!("Read-only view: {value}");
}

fn make_uppercase(value: &mut String) {
    *value = value.to_uppercase();
}

fn consume_and_return(value: String) {
    println!("Consumed value: {value}");
}
