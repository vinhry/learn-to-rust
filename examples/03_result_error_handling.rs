use std::env;

fn main() {
    // Usage: cargo run --example 03_result_error_handling -- 42 2
    let args: Vec<String> = env::args().collect();

    if args.len() != 3 {
        eprintln!("Usage: {} <a> <b>", args[0]);
        std::process::exit(1);
    }

    let result = divide_from_strings(&args[1], &args[2]);

    match result {
        Ok(value) => println!("Result: {value}"),
        Err(err) => {
            eprintln!("Error: {err}");
            std::process::exit(2);
        }
    }
}

fn divide_from_strings(a: &str, b: &str) -> Result<f64, String> {
    let left: f64 = a
        .parse()
        .map_err(|_| format!("Could not parse '{a}' as a number"))?;
    let right: f64 = b
        .parse()
        .map_err(|_| format!("Could not parse '{b}' as a number"))?;

    if right == 0.0 {
        return Err("Division by zero is not allowed".to_string());
    }

    Ok(left / right)
}
