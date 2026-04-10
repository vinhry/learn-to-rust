#[derive(Debug)]
enum Status {
    Todo,
    InProgress,
    Done,
}

#[derive(Debug)]
struct Task {
    id: u32,
    title: String,
    status: Status,
}

fn print_task(task: &Task) {
    let label = match task.status {
        Status::Todo => "TODO",
        Status::InProgress => "IN_PROGRESS",
        Status::Done => "DONE",
    };

    println!("[{}] {} - {}", task.id, task.title, label);
}

fn main() {
    let tasks = vec![
        Task {
            id: 1,
            title: "Learn struct".to_string(),
            status: Status::Done,
        },
        Task {
            id: 2,
            title: "Learn enum".to_string(),
            status: Status::InProgress,
        },
        Task {
            id: 3,
            title: "Practice match".to_string(),
            status: Status::Todo,
        },
    ];

    for task in &tasks {
        print_task(task);
    }
}
