use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();

    let producer = thread::spawn(move || {
        let nums = vec![1, 2, 3, 4, 5];
        for n in nums {
            tx.send(n * n).expect("send failed");
        }
    });

    let mut total = 0;
    for value in rx {
        total += value;
    }

    producer.join().expect("thread join failed");
    println!("sum of squares = {total}");
}
