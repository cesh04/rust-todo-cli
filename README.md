# Doit - Simple CLI Todo App

A basic command-line todo application written in Rust for learning purposes.

## Features

- Add new todos with title, description, priority, and deadline
- List all todos sorted by priority
- Mark todos as completed
- Clear low-priority tasks
- Show detailed view of specific todos

## Usage

```bash
# Show all todos
cargo run

# Add a new todo
cargo run add

# Mark todo as completed (replace 0 with todo index)
cargo run complete 0

# Show details of a specific todo
cargo run show 0

# Clear low priority todos (priority < 7)
cargo run clear
```

## Installation

1. Make sure you have Rust installed
2. Clone this repository
3. Run `cargo build` to compile
4. Use `cargo run` to start the application

## Learning Project

This is a beginner Rust project focused on learning:
- Basic Rust syntax and ownership
- File I/O operations
- JSON serialization with serde
- Command line argument parsing
- Vector operations and sorting