// The command line: what the user can type, and which TodoList method each command calls.

mod todo;

#[cfg(test)]
mod tests;

use clap::{Parser, Subcommand};
use std::error::Error;
use todo::TodoList;

const FILE: &str = "todo.json";

/// A simple command-line to-do list
#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Command,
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
    /// Show tasks in a full-screen view
    View,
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
        Command::View => todos.show()?,
    }

    todos.save(FILE)?;
    Ok(())
}