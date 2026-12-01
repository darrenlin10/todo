// The to-do list itself: the Task and TodoList structs

use ratatui::crossterm::event;
use ratatui::widgets::{Block, List};
use serde::{Deserialize, Serialize};
use std::error::Error;
use std::fmt;
use std::fs;
use std::path::Path;

#[derive(Serialize, Deserialize)]
pub struct Task {
    pub id: u32,
    pub text: String,
    pub done: bool,
}

impl fmt::Display for Task {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let check = if self.done { "x" } else { " " };
        write!(f, "{}. [{}] {}", self.id, check, self.text)
    }
}

#[derive(Serialize, Deserialize)]
pub struct TodoList {
    pub tasks: Vec<Task>,
    pub next_id: u32,
}

impl TodoList {
    pub fn new() -> Self {
        Self {
            tasks: Vec::new(),
            next_id: 1,
        }
    }

    pub fn add(&mut self, text: String) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        self.tasks.push(Task {
            id,
            text,
            done: false,
        });
        id
    }

    pub fn mark_done(&mut self, id: u32) -> Result<(), String> {
        match self.tasks.iter_mut().find(|t| t.id == id) {
            Some(task) => {
                task.done = true;
                Ok(())
            }
            None => Err(format!("no task with id {id}")),
        }
    }

    pub fn remove(&mut self, id: u32) -> Result<(), String> {
        let before = self.tasks.len();
        self.tasks.retain(|t| t.id != id);
        if self.tasks.len() == before {
            Err(format!("no task with id {id}"))
        } else {
            Ok(())
        }
    }

    pub fn print(&self) {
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

    pub fn show(&self) -> std::io::Result<()> {
        let lines: Vec<String> = self.tasks.iter().map(|t| t.to_string()).collect();
        let done = self.tasks.iter().filter(|t| t.done).count();
        let total = self.tasks.len();
        let list = List::new(lines).block(
            Block::bordered()
                .title(" My tasks ")
                .title_bottom(format!(" {done} of {total} done · press any key to close ")),
        );

        ratatui::run(|terminal| {
            terminal.draw(|frame| frame.render_widget(list, frame.area()))?;
            // wait until a key is pressed
            while !event::read()?.is_key_press() {}
            Ok(())
        })
    }

    pub fn load(path: &str) -> Result<Self, Box<dyn Error>> {
        if !Path::new(path).exists() {
            return Ok(Self::new());
        }
        let text = fs::read_to_string(path)?;
        let todos: Self = serde_json::from_str(&text)?;
        Ok(todos)
    }

    pub fn save(&self, path: &str) -> Result<(), Box<dyn Error>> {
        let text = serde_json::to_string_pretty(self)?;
        fs::write(path, text)?;
        Ok(())
    }
}