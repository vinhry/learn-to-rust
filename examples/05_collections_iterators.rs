use std::collections::HashMap;

fn word_frequency(input: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();

    input
        .split_whitespace()
        .map(|w| w.to_lowercase())
        .for_each(|w| {
            let entry = counts.entry(w).or_insert(0);
            *entry += 1;
        });

    counts
}

fn main() {
    let text = "Rust rust ownership safety rust";
    let counts = word_frequency(text);

    let mut items: Vec<_> = counts.iter().collect();
    items.sort_by_key(|(word, _)| *word);

    for (word, count) in items {
        println!("{word}: {count}");
    }
}
