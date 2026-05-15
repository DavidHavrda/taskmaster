use core::task;
use std::{
    io::{self, Write},
    iter::Skip,
};

#[derive(Debug, Clone)]
struct Task {
    title: String,
}

impl Task {
    fn new(title: String) -> Self {
        Self { title }
    }
}

fn input_string(message: &str) -> String {
    println!("{}", message);
    print!("> ");
    io::stdout().flush().expect("Could not flush stdout");
    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

    let input = input.trim();
    input.to_string()
}

fn main() {
    println!("--- Welcome to Rusty Taskmaster ---");

    let mut tasklist: Vec<Task> = Vec::new();

    loop {
        let input = input_string("What do you want to do?");

        match input.as_str() {
            "exit" => {
                println!("See ya later!");
                break;
            }
            "add" => {
                let input = input_string("Task name:");
                let current_task: String = input.to_string();

                let new_task = Task::new(current_task);

                tasklist.push(new_task);
            }
            "remove" => {
                let input = input_string("What is the index of the task you wish to remove");

                if let Ok(idx) = input.parse::<usize>() {
                    if idx < tasklist.len() {
                        let removed_task = tasklist.remove(idx);
                        println!("Successfully removed: {:?}", removed_task);
                    } else {
                        println!(" Error: No task exists at index {}.", idx);
                    }
                } else {
                    println!(" Error: '{}' is not a valid number!", input);
                }
            }
            _ => {
                println!("{} is not a valid command, please try again", input)
            }
        }

        println!("Current Tasks: {:?}", tasklist)
    }
}
