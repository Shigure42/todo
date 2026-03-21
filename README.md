# Todo TUI

A minimalist terminal todo manager built with Rust.

## Features

- **Create** todos with `a`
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
| `j` / `k` or `↑` / `↓` | Navigate list |
| `Enter` | Open detail / go back from detail |
| `space` | Toggle complete |
| `e` | Edit note |
| `p` | Cycle priority |
| `a` | New todo |
| `d` | Delete todo |
| `y` | Confirm delete |
| `n` | Cancel delete |
| `Ctrl+s` | Save note |
| `Esc` | Back / Cancel |
| `q` | Quit |
| `Ctrl+c` | Force quit |

## Data

Todos are stored in `.todo/todo.db` (SQLite). Completed todos older than 30 days are hidden.

## CLI Usage

```bash
todo -l                    # List all todos
todo add "title"           # Add a todo
todo add "title" -c note   # Add with comment
todo add "title" -p S      # Add with priority (S/A/B/C)
todo done 1                # Mark todo #1 as done
todo delete 1              # Delete todo #1
todo comment 1 "note"      # Add comment to todo #1
todo json                  # Export as JSON
cat file.json | todo -i    # Import from JSON
```

## Project Structure

```
src/
├── main.rs          # Entry point, TUI/CLI mode dispatch
├── cli.rs           # CLI command implementations
├── actions.rs       # AppAction enum
├── app.rs           # App state, Screen enum
├── error.rs         # Error types
├── db/              # Database connection & migrations
├── domain/          # Domain models
├── entity/          # SeaORM entity (todo_item)
├── repository/      # Database queries
├── screens/         # UI rendering (list, detail, editor, etc.)
└── tui/             # TUI initialization and event handling
```

## Tech Stack

- ratatui 0.30 (TUI)
- crossterm 0.28 (terminal I/O)
- sea-orm 1.1 + SQLite (persistence)
- tokio (async runtime)
