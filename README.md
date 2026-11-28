# Todo CLI

A small interactive command line task manager written in Rust. Tasks are saved to a plain text file, so they are still there the next time you run the program.

Built while working through *The Rust Programming Language* book, as a practice project for structs, `Vec`, `match`, modules, error handling, and file I/O.

## Features

- Add tasks with a name and an optional description
- List all tasks, with `[ ]` for pending and `[x]` for done
- Mark a task as done by its ID
- Remove a task by its ID
- Tasks persist between runs in `tasks.txt`
- Invalid menu input and non-numeric IDs are handled without crashing

## Requirements

- Rust 1.85 or later (edition 2024). Install it with [rustup](https://rustup.rs).

## Getting started

```bash
git clone https://github.com/ayorex11/todo-rust
cd todo
cargo run
```

## Usage

The app shows a numbered menu:

```
enter 1 to add to the Todo List
enter 2 to list items in your Todo List
enter 3 to mark an item on your list as done
enter 4 to remove item from your list
enter 0 to exit app.
```

### Example session

```
Welcome to your Todo List
Please enter a number:
1
Add your task
Enter task name
buy milk
Enter description or leave blank
from the corner shop
Added buy milk

Please enter a number:
2
Your tasks
1. [ ] buy milk

Please enter a number:
3
1. [ ] buy milk
Input ID of task you want to mark as done
1
Marked 1 as done

Please enter a number:
0
Thanks for using the todo app
```

## Project structure

```
todo
├── Cargo.toml
├── tasks.txt        # created automatically on first save
└── src
    ├── main.rs      # menu loop and user input
    ├── lib.rs       # declares the task module
    └── task.rs      # Task struct, add/list/done/remove, load/save
```

`main.rs` handles only input and output. All task logic lives in the library crate (`task.rs`), as recommended in Chapter 12 of the book.

## How storage works

Tasks are stored in `tasks.txt`, one per line, in the format:

```
id|done|name|description
```

For example:

```
1|true|buy milk|from the corner shop
2|false|learn rust|
```

On startup the file is read and turned into a `Vec<Task>`. After every change the whole list is written back to the file. Lines that cannot be parsed are skipped. A description may contain `|` characters, because each line is split into at most four fields.

## Known limitations

- A task name containing `|` will corrupt that line when it is loaded
- Descriptions are saved but not shown in the list
- The whole file is rewritten on every change, which is fine for small lists
- No protection against two copies of the program writing at the same time

## Ideas for improvement

- Accept command line arguments, such as `todo add "buy milk"`, using a `Command` enum
- Show descriptions in the task list
- Add a command to clear all completed tasks
- Add unit tests for the task functions
- Replace the text file with SQLite

## What I learned

- Splitting a project into a binary and a library crate with modules
- Reading and writing files with `std::fs`
- Parsing user input and handling failures with `match` and `Result`
- Passing `&mut Vec<T>` to functions that change data in place