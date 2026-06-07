# cs — Claude Sessions CLI

A terminal tool for browsing, renaming, and deleting [Claude Code](https://claude.ai/code) sessions.

## Install

Requires [Rust](https://rustup.rs).

```sh
git clone <repo>
cd claude-sessions
cargo build --release
cp target/release/cs ~/.cargo/bin/
```

## Usage

```
cs              Launch the interactive TUI browser
cs list         List all sessions in a table
cs show <id>    Print a session's conversation
cs rename <id> <name>
cs delete <id>  Delete a session (prompts for confirmation)
cs stats        Show token usage and model breakdown
```

Session IDs can be abbreviated to any unique prefix — `cs show 80f3b` works just as well as the full UUID.

## TUI

Run `cs` with no arguments to open the browser.

```
┌─ Sessions (22) ─────────────┐ ┌─ Detail ──────────────────────────────────┐
│ > [•] Build claude sessio…  │ │ Session: 80f3be33-f38d-4d73-8031-b4e43…   │
│       b9b30dc1              │ │ Project: ~/code/dani/claude-sessions       │
│       serene-jumping-nebula │ │ Created: 2026-06-08 09:51 UTC              │
│       sharded-hugging-lant… │ │ Messages: 128   Status: active             │
│                             │ │                                            │
│ / filter: _                 │ │ [You]                                      │
│                             │ │   I want to create a rust cli app that…    │
└─────────────────────────────┘ └────────────────────────────────────────────┘
 d:delete  r:rename  /:filter  q:quit
```

| Key | Action |
|-----|--------|
| `j` / `k` or arrows | Navigate sessions |
| `J` / `K` | Scroll detail pane |
| `/` | Filter sessions by title, project, or ID |
| `r` | Rename selected session |
| `d` | Delete selected session (asks `y/N`) |
| `q` / `Esc` | Quit |

Active sessions are marked with `•`.

## How it works

Sessions live in `~/.claude/projects/` as `.jsonl` transcript files. `cs` reads those files directly — it never calls the Claude Code CLI or any API.

Custom names (from `cs rename`) are stored in a sidecar file `~/.claude/projects/<project>/cs-meta.json` so the original transcripts are never modified.

Title resolution order: custom name → AI-generated title → session slug → UUID prefix.
