use std::io;

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
pub struct Todo {
    pub title: String,
    pub description: String,
    pub priority: u8,
    pub deadline: String,
    pub completed: bool,
}

impl Todo {
    pub fn add_todo(todos: &mut Vec<Todo>) {
        println!("Enter title:");
        let mut title = String::new();
        io::stdin().read_line(&mut title).unwrap();
        
        println!("Enter description:");
        let mut description = String::new();
        io::stdin().read_line(&mut description).unwrap();
        
        println!("Enter priority (0-9):");
        let mut priority = String::new();
        io::stdin().read_line(&mut priority).unwrap();
        let priority: u8 = priority.trim().parse().unwrap_or(0);
        
        println!("Enter deadline (dd-mm-yyyy):");
        let mut deadline = String::new();
        io::stdin().read_line(&mut deadline).unwrap();
        
        let todo = Todo {
            title: title.trim().to_string(),
            description: description.trim().to_string(),
            priority,
            deadline: deadline.trim().to_string(),
            completed: false,
        };
        
        todos.push(todo);
    }
    
    pub fn show_details(&self) {
        println!("Title: {}", self.title);
        println!("Description: {}", self.description);
        println!("Priority: {}", self.priority);
        println!("Deadline: {}", self.deadline);
        println!("Status: {}", if self.completed { "Completed" } else { "Pending" });
    }
}

pub fn display_todos(todos: &Vec<Todo>) {
    if todos.is_empty() {
        println!("No todos!");
        return;
    }
    
    let mut sorted_todos = todos.clone();
    sorted_todos.sort_by(|a, b| b.priority.cmp(&a.priority));
    
    println!("\n--- To-Do List ---");
    for (i, todo) in sorted_todos.iter().enumerate() {
        let status = if todo.completed { "[DONE]" } else { "[TODO]" };
        println!(
            "{}: {} - Priority: {} - Deadline: {} {}",
            i, todo.title, todo.priority, todo.deadline, status
        );
    }
    println!();
}
