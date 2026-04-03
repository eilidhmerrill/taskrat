# taskrat

A simple todo list (for now)

This is a [Ratatui] app.

[Ratatui]: https://ratatui.rs

## Build & Run

```bash
git clone https://github.com/eilidhmerrill/taskrat.git
cargo run --release
```

## Keybinds

### Default Mode
* **\<Enter>** to enter *task create mode*.
* **\<Up/Down>** to scroll through tasks.
* **\<Space>** to toggle task completion status.
* **\<Del>** to delete a task.
* **\<q>** to auto-save tasks & exit the app.

### Task Create Mode
* **\<Enter>** to save the new task & return to *default mode*.
* **\<Esc>** to cancel creating a new task & return to *default mode*.

## License

Copyright (c) eilidh

This project is licensed under the MIT license ([LICENSE] or <http://opensource.org/licenses/MIT>)

[LICENSE]: ./LICENSE
