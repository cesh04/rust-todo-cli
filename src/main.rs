mod storage;
mod todo;

use std::env;
use storage::{load_todos, save_todos};
use todo::{display_todos, Todo};

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut todos = load_todos();

    if args.len() == 1 {
        display_todos(&todos);
        return;
    }

    match args[1].as_str() {
        "add" => {
            Todo::add_todo(&mut todos);
            save_todos(&todos);
            println!("To-do added!");
            display_todos(&todos);
        }
        "list" => {
            display_todos(&todos);
        }
        "complete" => {
            if args.len() > 2 {
                let index: usize = args[2].parse().unwrap_or(999);
                if index < todos.len() {
                    todos[index].completed = true;
                    save_todos(&todos);
                    println!("Task completed!");
                    display_todos(&todos);
                } else {
                    println!("Invalid index!");
                }
            }
        }
        "clear" => {
            todos.retain(|t| t.priority >= 7);
            save_todos(&todos);
            println!("Low priority tasks cleared!");
            display_todos(&todos);
        }
        "show" => {
            if args.len() > 2 {
                let index: usize = args[2].parse().unwrap_or(999);
                if index < todos.len() {
                    todos[index].show_details();
                } else {
                    println!("Invalid index!");
                }
            }
        }
        _ => {
            println!("Usage: doit [add|list|complete <index>|clear|show <index>]");
        }
    }
}
