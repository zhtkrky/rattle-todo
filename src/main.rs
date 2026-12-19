mod rules;

use std::io;

struct Task {
    title: String,
    done: bool,
}

fn main() {
    let stdin = io::stdin();
    let mut tasks: Vec<Task> = Vec::new();
    let mut line = String::new();

    println!("Todo commands: add <task>, list, done <number>, quit");
    loop {
        line.clear();
        match stdin.read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => {}
            Err(error) => {
                eprintln!("Could not read input: {}", error);
                break;
            }
        }

        let input = line.trim();
        if input == "quit" {
            break;
        } else if input == "list" {
            if tasks.is_empty() {
                println!("No tasks yet.");
            }
            for (index, task) in tasks.iter().enumerate() {
                let status = if task.done { "x" } else { " " };
                println!("{}. [{}] {}", index + 1, status, task.title.as_str());
            }
        } else if let Some(title) = input.strip_prefix("add ") {
            let title = title.trim();
            tasks.push(Task {
                title: String::from(title),
                done: false,
            });
            println!("Added task {}.", tasks.len());
        } else if let Some(number) = input.strip_prefix("done ") {
            let number = match number.trim().parse::<usize>() {
                Ok(number) if number > 0 => number,
                _ => {
                    println!("Enter a positive task number, e.g. done 1.");
                    continue;
                }
            };
            match tasks.get_mut(number - 1) {
                Some(task) => {
                    if rules::complete(&mut task.done) {
                        println!("Completed task {}.", number);
                    } else {
                        println!("Task {} is already complete.", number);
                    }
                }
                None => println!("No task {}. Type list to see your tasks.", number),
            }
        } else if input == "add" {
            println!("Enter a task title, e.g. add Buy milk.");
        } else if input == "done" {
            println!("Enter a positive task number, e.g. done 1.");
        } else if !input.is_empty() {
            println!("Unknown command. Try add <task>, list, done <number>, or quit.");
        }
    }
}
