use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Serialize, Deserialize, Debug)]
struct Todo {
    id: u32,
    title: String,
    completed: bool,
}

#[derive(Serialize, Deserialize, Debug)]
struct TodoList {
    todos: Vec<Todo>,
    next_id: u32,
}
enum Command {
    Add(String),
    List,
    Done(u32),
    Remove(u32),
}

impl TodoList {
    fn new() -> Self {
        TodoList {
            todos: Vec::new(),
            next_id: 1,
        }
    }

    fn add(&mut self, title: String) {
        let todo = Todo {
            id: self.next_id,
            title,
            completed: false,
        };
        self.todos.push(todo);
        self.next_id += 1;
    }

    fn list(&self) {
        if self.todos.is_empty() {
            println!("Your list is empty!");
            return;
        }
        for todo in &self.todos {
            let status = if todo.completed { "[x]" } else { "[ ]" };
            // Added ID to the print so you know which ID to use for 'done' or 'remove'
            println!("{}: {} {}", todo.id, status, todo.title);
        }
    }

    fn done(&mut self, id: u32) {
        // .iter_mut() gives us a mutable reference to each item
        // We use .find() which returns an Option.
        // If it finds the todo, we toggle completed.
        if let Some(todo) = self.todos.iter_mut().find(|t| t.id == id) {
            todo.completed = true;
        } else {
            eprintln!("Could not find todo with ID {}", id);
        }
    }

    fn remove(&mut self, id: u32) {
        // .retain() keeps only the elements that match the condition
        self.todos.retain(|t| t.id != id);
    }

    fn save_to_file(&self) -> Result<(), Box<dyn std::error::Error>> {
        let file = std::fs::File::create("todos.json")?;
        serde_json::to_writer_pretty(file, self)?; // Turns the whole struct into a JSON file
        Ok(())
    }

    fn load_from_file() -> Result<Self, Box<dyn std::error::Error>> {
        let path = "todos.json";

        // Check if the file exists first
        if !Path::new(path).exists() {
            // Just return a fresh list if no file is found
            return Ok(TodoList::new());
        }

        let file = std::fs::File::open(path)?;
        let list = serde_json::from_reader(file)?;
        Ok(list)
    }
}

fn parse_command(args: Vec<String>) -> Result<Command, String> {
    if args.len() < 2 {
        return Err("Usage: todo [add|list|done|remove] [args]".to_string());
    }

    // Matching on string slices (&str) is more efficient and readable
    match args[1].as_str() {
        "list" => Ok(Command::List),
        "add" => {
            if args.len() < 3 {
                return Err("Add requires a title".to_string());
            }
            Ok(Command::Add(args[2..].join(" "))) // join(" ") handles titles with spaces
        }
        "done" => {
            if args.len() < 3 {
                return Err("Done requires an ID".to_string());
            }
            let id = args[2].parse().map_err(|_| "ID must be a number")?;
            Ok(Command::Done(id))
        }
        "remove" => {
            if args.len() < 3 {
                return Err("Remove requires an ID".to_string());
            }
            let id = args[2].parse().map_err(|_| "ID must be a number")?;
            Ok(Command::Remove(id))
        }
        _ => Err("Unknown command".to_string()),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    // 1. LOAD: Try to load existing data. If it fails, start fresh.
    let mut todo_list = TodoList::load_from_file().unwrap_or_else(|_| TodoList::new());

    // 2. PARSE: Determine what the user wants to do
    let command = match parse_command(args) {
        Ok(cmd) => cmd,
        Err(e) => {
            eprintln!("Error: {}", e);
            return;
        }
    };

    // 3. EXECUTE: Perform the action
    match command {
        Command::Add(title) => {
            todo_list.add(title);
            println!("Added successfully.");
        }
        Command::List => todo_list.list(),
        Command::Done(id) => todo_list.done(id),
        Command::Remove(id) => todo_list.remove(id),
    }

    // 4. SAVE: Always try to save the state before the program exits
    if let Err(e) = todo_list.save_to_file() {
        eprintln!("Failed to save todos: {}", e);
    }
}
