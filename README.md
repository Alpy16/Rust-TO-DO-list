# Rust Todo Engine

A persistent command-line task manager built with a focus on ownership, custom error handling, and JSON serialization.

## Features
- Command-Line Interface: Executes actions via arguments (add, list, done, remove).
- Persistent Storage: Maintains a local todos.json file to preserve state between sessions.
- Dynamic Title Handling: Supports multi-word task titles by joining command-line slices.

## Technical Implementation
- Serialization: Implements #[derive(Serialize, Deserialize)] on core data structures for automated JSON translation via Serde.
- State Management: Uses a centralized TodoList struct to manage memory-safe vectors and unique ID generation.
- Error Handling: Utilizes Box<dyn std::error::Error> for flexible I/O error reporting and custom Result types for command parsing.
- Match Patterns: Employs an Enum-based Command system to dispatch logic based on CLI input.

## Usage
To add a task:
cargo run -- add buy groceries

To list all tasks:
cargo run -- list

To mark a task as completed:
cargo run -- done 1

To remove a task:
cargo run -- remove 1