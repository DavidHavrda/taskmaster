use core::task;
use std::io::{self, Write};

#[derive(Debug)]
struct Task {
    title: String,
}

impl Task {
    fn new(title: String) -> Self {
        Self { title }
    }
}

fn main() {
    println!("--- Welcome to Rusty Taskmaster ---");

    let mut tasklist: Vec<Task> = Vec::new();

    loop {
        let current_task: String;
        print!("> ");
        io::stdout().flush().expect("Could not flush stdout");
        let mut input = String::new();

        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        let input = input.trim();

        if input == "exit" {
            println!("See ya later!");
            break;
        }

        current_task = input.to_string();

        let new_task = Task::new(current_task);

        tasklist.push(new_task);

        println!("Current Tasks: {:?}", tasklist)
    }
}
