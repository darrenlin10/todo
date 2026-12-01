use serde::{Deserialize, Serialize};
use std::error::Error;
use std::fs;
use std::path::Path;

const FILE: &str = "todo.json";

use clap::{Parser, Subcommand};
use std::fmt;

/// A simple command-line to-do list
#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Serialize, Deserialize)]
struct Task {
    id: u32,
    text: String,
    done: bool,
}

impl fmt::Display for Task {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let check = if self.done { "x" } else { " " };
        write!(f, "{}. [{}] {}", self.id, check, self.text)
    }
}

#[derive(Serialize, Deserialize)]
struct TodoList {
    tasks: Vec<Task>,
    next_id: u32,
}

impl TodoList {
    fn new() -> Self {
        Self {
            tasks: Vec::new(),
            next_id: 1,
        }
    }

    fn add(&mut self, text: String) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        self.tasks.push(Task {
            id,
            text,
            done: false,
        });
        id
    }

    fn print(&self) {
        if self.tasks.is_empty() {
            println!("No tasks yet.");
            return;
        }
        for task in &self.tasks {
            println!("{task}");
        }
        let done = self.tasks.iter().filter(|t| t.done).count();
        let total = self.tasks.len();
        println!("{done} of {total} done");
    }

    fn load(path: &str) -> Result<Self, Box<dyn Error>> {
        if !Path::new(path).exists() {
            return Ok(Self::new());
        }
        let text = fs::read_to_string(path)?;
        let todos: Self = serde_json::from_str(&text)?;
        Ok(todos)
    }

    fn save(&self, path: &str) -> Result<(), Box<dyn Error>> {
        let text = serde_json::to_string_pretty(self)?;
        fs::write(path, text)?;
        Ok(())
    }

    fn mark_done(&mut self, id: u32) -> Result<(), String> {
        match self.tasks.iter_mut().find(|t| t.id == id) {
            Some(task) => {
                task.done = true;
                Ok(())
            }
            None => Err(format!("no task with id {id}")),
        }
    }

    fn remove(&mut self, id: u32) -> Result<(), String> {
        let before = self.tasks.len();
        self.tasks.retain(|t| t.id != id);
        if self.tasks.len() == before {
            Err(format!("no task with id {id}"))
        } else {
            Ok(())
        }
    }
}

#[derive(Subcommand)]
enum Command {
    /// Add a new task
    Add { text: String },
    /// Show all tasks
    List,
    /// Mark a task as done
    Done { id: u32 },
    /// Delete a task
    Remove { id: u32 },
}

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    let mut todos = TodoList::load(FILE)?;

    match cli.command {
        Command::Add { text } => {
            let id = todos.add(text);
            println!("Added task {id}");
        }
        Command::List => todos.print(),
        Command::Done { id } => {
            todos.mark_done(id)?;
            println!("Marked task {id} as done");
        }
        Command::Remove { id } => {
            todos.remove(id)?;
            println!("Removed task {id}");
        }
    }

    todos.save(FILE)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_gives_each_task_a_new_id() {
        let mut todos = TodoList::new();
        assert_eq!(todos.add("a".to_string()), 1);
        assert_eq!(todos.add("b".to_string()), 2);
        assert_eq!(todos.tasks.len(), 2);
    }

    #[test]
    fn mark_done_marks_the_task() {
        let mut todos = TodoList::new();
        let id = todos.add("a".to_string());
        assert!(todos.mark_done(id).is_ok());
        assert!(todos.tasks[0].done);
    }

    #[test]
    fn removed_ids_are_not_reused() {
        let mut todos = TodoList::new();
        todos.add("a".to_string());
        let b = todos.add("b".to_string());
        assert!(todos.remove(b).is_ok());
        assert_eq!(todos.tasks.len(), 1);
        assert_eq!(todos.add("c".to_string()), 3);
    }

    #[test]
    fn unknown_id_is_an_error() {
        let mut todos = TodoList::new();
        assert!(todos.mark_done(42).is_err());
        assert!(todos.remove(42).is_err());
    }

    #[test]
    fn save_then_load_gives_back_the_same_list() {
        let mut todos = TodoList::new();
        todos.add("a".to_string());
        todos.mark_done(1).unwrap();
        todos.save("test_todo.json").unwrap();
        let loaded = TodoList::load("test_todo.json").unwrap();
        fs::remove_file("test_todo.json").unwrap();
        assert_eq!(loaded.tasks.len(), 1);
        assert!(loaded.tasks[0].done);
        assert_eq!(loaded.next_id, 2);
    }
}