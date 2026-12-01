# todo: a command-line to-do list in Rust

A small command-line to-do list. You can add tasks, list them, mark them done, remove them, and open a full-screen view of the list. Tasks are saved to a `todo.json` file in the current folder, so they're still there the next time you run the program.

CIS 1905 (Rust Programming) final project, by Darren Lin.

## Features

| Command | What it does |
| --- | --- |
| `todo add "<text>"` | Adds a task and prints its id |
| `todo list` | Shows every task with a checkbox, plus how many are done |
| `todo done <id>` | Marks a task as done |
| `todo remove <id>` | Deletes a task (ids are never reused) |
| `todo view` | Shows the list in a full-screen view; press any key to close it |
| `todo --help` | Shows all commands |

- The list is loaded at startup and saved automatically after every command.
- Mistakes give a clear error message instead of a crash: an id that doesn't exist, a missing or invalid argument, or a broken save file.

## Building and running

You need Rust 1.88 or newer (https://rustup.rs). If you already have Rust, `rustup update` gets you a new enough version. From this folder:

```bash
# run without installing (everything after -- goes to the program)
cargo run -- list

# or install a `todo` command you can run from anywhere
cargo install --path .
todo list
```

The list is stored in `todo.json` in whatever folder you run the command from. Put quotes around task text that has spaces: `todo add "Buy milk"`.

## Project structure

| File | What's in it |
| --- | --- |
| `src/main.rs` | The command line: the `Cli` struct and `Command` enum that clap turns into the interface, plus `main` and `run`, which call the right `TodoList` method for each command |
| `src/todo.rs` | The to-do list itself: the `Task` and `TodoList` structs, the `Display` impl for `Task`, and every method (`add`, `mark_done`, `remove`, `print`, `show`, `load`, `save`) |
| `src/tests.rs` | Five tests for `TodoList`, run with `cargo test` |

`main.rs` includes the other two files with `mod todo;` and `mod tests;`. Anything marked `pub` in `todo.rs` can be used from the other files. `#[cfg(test)]` means `tests.rs` is only compiled when you run `cargo test`.

## Example session

```text
$ todo list
No tasks yet.
$ todo add "Buy milk"
Added task 1
$ todo add "Finish Rust homework"
Added task 2
$ todo add "Practice presentation"
Added task 3
$ todo done 2
Marked task 2 as done
$ todo list
1. [ ] Buy milk
2. [x] Finish Rust homework
3. [ ] Practice presentation
1 of 3 done
$ todo remove 1
Removed task 1
$ todo list
2. [x] Finish Rust homework
3. [ ] Practice presentation
1 of 2 done
$ todo add "Email TA"
Added task 4
$ todo list
2. [x] Finish Rust homework
3. [ ] Practice presentation
4. [ ] Email TA
1 of 3 done
```

Task 4 gets a new id even though task 1 was deleted, so an id always refers to the same task.

## Full-screen view

`todo view` uses the ratatui crate to draw the list inside a box that fills the terminal window. This is what it looks like with the first three tasks from the session above (trimmed to fit here):

```text
┌ My tasks ────────────────────────────────────────┐
│1. [ ] Buy milk                                   │
│2. [x] Finish Rust homework                       │
│3. [ ] Practice presentation                      │
│                                                  │
└ 1 of 3 done · press any key to close ────────────┘
```

Pressing any key closes the view and returns the terminal to normal.

How it works, in `TodoList::show` in `src/todo.rs`:

- Each task becomes one line of text through its `Display` impl. The lines go into a ratatui `List` widget, inside a `Block` widget that draws the border and the two titles.
- `ratatui::run` switches the terminal to full-screen mode, runs the drawing code, and restores the terminal afterward.
- `terminal.draw` draws one frame that covers the whole window (`frame.area()`).
- The program then waits for a key press. `is_key_press()` ignores key releases, which Windows also reports. Without it, the view could close as soon as you let go of the Enter key you used to run the command.

## Error handling

```text
$ todo done 7
Error: no task with id 7

$ todo done banana
error: invalid value 'banana' for '<ID>': invalid digit found in string

For more information, try '--help'.

$ todo add
error: the following required arguments were not provided:
  <TEXT>

Usage: todo add <TEXT>

For more information, try '--help'.

$ echo "oops" > todo.json
$ todo list
Error: expected value at line 1 column 1
```

When a command fails, nothing is saved, so the list is never left half-changed and a broken file is never overwritten.

## Help output

```text
$ todo --help
A simple command-line to-do list

Usage: todo <COMMAND>

Commands:
  add     Add a new task
  list    Show all tasks
  done    Mark a task as done
  remove  Delete a task
  view    Show tasks in a full-screen view
  help    Print this message or the help of the given subcommand(s)

Options:
  -h, --help  Print help
```

clap generates this whole interface from the `Command` enum in `src/main.rs`, including the help text and the input checking. The `///` comment above each variant becomes that command's description.

## How the data is saved

serde turns the to-do list into JSON. After adding two tasks, `todo.json` looks like this:

```json
{
  "tasks": [
    {
      "id": 1,
      "text": "Buy milk",
      "done": false
    },
    {
      "id": 2,
      "text": "Finish Rust homework",
      "done": false
    }
  ],
  "next_id": 3
}
```

## Tests

```text
$ cargo test
running 5 tests
test tests::add_gives_each_task_a_new_id ... ok
test tests::mark_done_marks_the_task ... ok
test tests::removed_ids_are_not_reused ... ok
test tests::unknown_id_is_an_error ... ok
test tests::save_then_load_gives_back_the_same_list ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

The tests check adding, marking done, removing, the errors for ids that don't exist, and that saving and then loading gives back the same list. They run in parallel, so the order of the lines can change between runs.

## Crates used

- **clap** (with the `derive` feature): turns the `Command` enum into the command-line interface, including `--help` and input checking.
- **serde** and **serde_json**: `#[derive(Serialize, Deserialize)]` generates the code that converts `Task` and `TodoList` to and from JSON.
- **ratatui**: draws the full-screen view for `todo view`.

## Rust concepts used

- Modules: splitting the code across files with `mod`, `pub` and `use`
- Structs, enums and `match`, plus `impl` methods that take only the access they need (`&self` to read, `&mut self` to change)
- Traits: implementing `Display` for `Task` by hand, and derive macros from external crates
- Closures and iterators: `iter_mut().find(...)`, `retain(...)`, `filter(...).count()`, `map(...).collect()`
- Error handling with `Result`, the `?` operator and `Box<dyn Error>`, with no `unwrap()` outside the tests
- Unit tests with `#[test]` and `#[cfg(test)]`

## What I'd do next

- Make the full-screen view interactive: arrow keys to pick a task, space to mark it done, `d` to delete it. That means drawing inside a loop and redrawing after every key press. The `TodoList` methods would stay the same, and the view would just call them.
- Add due dates and a command that lists overdue tasks.

## Acknowledgments

- The full-screen view comes from Professor Alexander's suggestion in the proposal feedback to try ratatui.
- Used AI tools to aid in understanding of the material