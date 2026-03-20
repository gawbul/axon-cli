# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Axon is an autonomous agentic workflow CLI tool for systems engineering, built in Rust. It uses the Anthropic Claude API (via the `rig-core` crate) to power an AI agent that can read/write files and execute shell commands. It features both a one-shot task runner and an interactive TUI chat interface built with `ratatui`.

## Build & Run Commands

```bash
cargo build              # Build the project
cargo run                # Launch interactive TUI chat (default command)
cargo run -- chat        # Explicit interactive chat mode
cargo run -- run -t "prompt"  # Run a one-shot task
cargo run -- init        # Initialize project (not yet implemented)
cargo test               # Run tests
cargo test <test_name>   # Run a single test
cargo clippy             # Lint
cargo fmt                # Format code
```

The binary is named `axon` (configured in Cargo.toml `[[bin]]`).

## Configuration

The Anthropic API key is resolved in this order:
1. `ANTHROPIC_API_KEY` environment variable
2. `.axon/settings.json` (local, project-level)
3. `~/.axon/settings.json` (global, user-level)

Settings files are JSON with key `"ANTHROPIC_API_KEY"`.

## Architecture

- **`src/main.rs`** — Entry point. Parses CLI args, initializes tracing, dispatches to orchestrator or TUI.
- **`src/lib.rs`** — Public module exports and shared `Result`/`Error` types.
- **`src/cli.rs`** — CLI argument definitions using `clap` derive. Three subcommands: `Init`, `Run`, `Chat` (default when no subcommand given).
- **`src/config.rs`** — Settings loader with local/global config merge (local takes precedence).
- **`src/error.rs`** — App-level error enum using `thiserror`.
- **`src/agent/orchestrator.rs`** — Core agent setup. Creates a `rig` agent with Anthropic client, registers tools, builds a system preamble with project context (OS, arch, working dir, file listing). `run_task()` sends prompts and optionally streams status updates to the TUI via an `mpsc` channel.
- **`src/agent/context.rs`** — Gathers project context (file list via `ignore` crate walker, OS info, working directory) injected into the agent preamble.
- **`src/agent/tui/`** — Interactive terminal UI:
  - `mod.rs` — Main event loop using `tokio::select!` over terminal events and action channel.
  - `app.rs` — App state: message history, input textarea, scroll state, actions enum.
  - `ui.rs` — Rendering logic with layout (logo, message history, input box, status bar).
- **`src/tools/`** — Agent tools implementing `rig::tool::Tool`:
  - `file.rs` — `ReadFile`, `WriteFile`, `ListDirectory` tools.
  - `shell.rs` — `ExecuteCommand` tool (runs shell commands via `sh -c` / `cmd /C`).

## Key Dependencies

- **`rig-core`** — LLM agent framework (tool registration, completion API)
- **`ratatui` + `crossterm` + `tui-textarea`** — Terminal UI
- **`ignore`** — Gitignore-aware file walking for project context
- **`clap`** (derive) — CLI parsing

## Rust Edition

Uses Rust **2024 edition** — requires a recent nightly or stable toolchain that supports it.
