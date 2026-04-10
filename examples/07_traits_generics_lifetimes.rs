trait Summary {
    fn summary(&self) -> String;
}

struct Article {
    title: String,
    author: String,
}

impl Summary for Article {
    fn summary(&self) -> String {
        format!("{} by {}", self.title, self.author)
    }
}

fn print_summary<T: Summary>(item: &T) {
    println!("{}", item.summary());
}

fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    let article = Article {
        title: "Ownership in Practice".to_string(),
        author: "Rust Learner".to_string(),
    };

    print_summary(&article);

    let a = "memory";
    let b = "safety";
    println!("longest = {}", longest(a, b));
}
