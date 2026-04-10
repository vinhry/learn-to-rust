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
