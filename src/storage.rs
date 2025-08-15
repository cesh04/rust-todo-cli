use crate::todo::Todo;
use std::fs::File;
use std::io::{Read, Write};

pub fn load_todos() -> Vec<Todo> {
    let mut file = match File::open("todos.json") {
        Ok(file) => file,
        Err(_) => return Vec::new(),
    };
    
    let mut contents = String::new();
    file.read_to_string(&mut contents).unwrap_or(0);
    
    serde_json::from_str(&contents).unwrap_or(Vec::new())
}

pub fn save_todos(todos: &Vec<Todo>) {
    let json = serde_json::to_string_pretty(todos).unwrap();
    let mut file = File::create("todos.json").unwrap();
    file.write_all(json.as_bytes()).unwrap();
}
