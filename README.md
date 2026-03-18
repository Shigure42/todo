# Todo TUI

A minimalist terminal todo manager built with Rust.

## Features

- **Create** todos with `n`, enter to save
- **Toggle** completion with `space`
- **Edit** notes with `e`, save with `Ctrl+s`
- **Priority** cycling with `p` (S → A → B → C)
- **Delete** with `d`, confirm with `y`
- **Quit** with `q` or `Ctrl+c`

## Quick Start

```bash
cargo build --release
./target/release/todo
```

## Keybindings

| Key | Action |
|-----|--------|
| `j` / `k` | Navigate list |
| `Enter` | Open detail |
| `space` | Toggle complete |
| `e` | Edit note |
| `p` | Cycle priority |
| `n` | New todo |
| `d` | Delete todo |
| `y` | Confirm delete |
| `Ctrl+s` | Save note |
| `Esc` | Back / Cancel |
| `q` | Quit |
| `Ctrl+c` | Force quit |

## Data

Todos are stored in `.todo/todo.db` (SQLite). Completed todos older than 30 days are hidden.

## Project Structure

```
src/
├── main.rs          # Entry point, event loop, key handling
├── commands.rs      # Repository wrappers
├── actions.rs       # AppAction enum
├── app.rs           # App state, Screen enum
├── input.rs         # Key translation
├── error.rs         # Error types
├── db/              # Database connection & migrations
├── entity/          # SeaORM entity (todo_item)
├── repository/      # Database queries
├── screens/         # UI rendering (list, detail, editor, etc.)
└── service/         # Business logic
```

## Tech Stack

- ratatui 0.30 (TUI)
- crossterm 0.28 (terminal I/O)
- sea-orm 1.1 + SQLite (persistence)
- tokio (async runtime)
