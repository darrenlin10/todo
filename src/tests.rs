// Tests for TodoList. Run them with `cargo test`.

use crate::todo::TodoList;
use std::fs;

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