macro_rules! make_pair {
    ($a:expr, $b:expr) => {
        ($a, $b)
    };
}

fn first_byte(s: &str) -> Option<u8> {
    // Safe API; no caller-visible unsafe required.
    s.as_bytes().first().copied()
}

fn main() {
    let p = make_pair!(10, 20);
    println!("pair = {:?}", p);

    let fb = first_byte("rust");
    println!("first byte = {:?}", fb);
}
