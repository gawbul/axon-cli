# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Axon is an autonomous agentic workflow CLI tool for systems engineering, built in Rust. It uses a local Ollama LLM (via the `rig-core` crate) to power an AI agent that can read/write files and execute shell commands. It features both a one-shot task runner and an interactive TUI chat interface built with `ratatui`. The agent maintains conversation history across messages using rig-core's `Chat` trait.

## Build & Run Commands

The project uses [mise](https://mise.jdx.dev/) for tool management and task running:

```bash
mise run build           # Build the project (debug)
mise run build:release   # Build the project (release)
mise run test            # Run tests with nextest
mise run test:cargo      # Run tests with cargo test (includes doc-tests)
mise run lint            # Clippy with warnings as errors
mise run fmt             # Format code
mise run fmt:check       # Check formatting only
mise run audit           # Audit deps for vulnerabilities
mise run deny            # Check dependency policy (licenses, advisories)
mise run machete         # Find unused dependencies
mise run check           # All checks (fmt, lint, test, audit, hk)
mise run fix             # Auto-fix all (fmt + hk fix)
mise run run             # Launch interactive TUI chat
mise run run:task "prompt"  # Run a one-shot task
mise run clean           # Remove build artifacts
```

Direct cargo commands also work:

```bash
cargo build              # Build the project
cargo run                # Launch interactive TUI chat (default command)
cargo run -- chat        # Explicit interactive chat mode
cargo run -- run -t "prompt"  # Run a one-shot task
cargo run -- init        # Initialize project (not yet implemented)
cargo test               # Run tests
cargo clippy             # Lint
cargo fmt                # Format code
```

The binary is named `axon` (configured in Cargo.toml `[[bin]]`).

## Pre-commit Hooks

The project uses [hk](https://hk.jdx.dev/) for git hook management, configured in `hk.pkl`:

```bash
mise run hk:check        # Run all hk linter checks
mise run hk:fix          # Auto-fix all fixable issues
mise run hk:install      # Install git hooks
mise run hk:validate     # Validate hk.pkl configuration
```

**pre-commit**: file hygiene (trailing whitespace, newlines, merge conflicts, private keys, large files, branch protection), formatting (cargo fmt, taplo, shfmt), linting (cargo clippy, shellcheck, markdown-lint)

**pre-push**: cargo check, cargo test, cargo audit, detect-private-key, cargo machete

**commit-msg**: conventional commit validation

## Configuration

Settings are loaded from JSON files with local taking precedence over global:

1. `.axon/settings.json` (local, project-level)
2. `~/.axon/settings.json` (global, user-level)

Environment variables take precedence over settings files.

Available settings keys / environment variables:

- `"OLLAMA_ENDPOINT"` — Ollama API base URL (defaults to `http://localhost:11434`). Also falls back to `OLLAMA_API_BASE_URL` env var.
- `"OLLAMA_MODEL"` — Model to use (defaults to `llama3.1`)
- `"WORKSPACE_DIR"` — Workspace root for tool sandboxing (defaults to current directory)
- `"STATUSLINE"` — Array of statusline fields to display (defaults to `["model", "context", "tokens", "tps"]`)

## Architecture

- **`src/main.rs`** — Entry point. Parses CLI args, initializes tracing (file-based in TUI mode, stdout otherwise), dispatches to orchestrator or TUI.
- **`src/lib.rs`** — Public module exports.
- **`src/cli.rs`** — CLI argument definitions using `clap` derive. Three subcommands: `Init`, `Run`, `Chat` (default when no subcommand given).
- **`src/config.rs`** — Settings loader with local/global config merge (local takes precedence). All JSON keys are uppercase. Supports `OLLAMA_ENDPOINT`, `OLLAMA_MODEL`, `WORKSPACE_DIR`, and `STATUSLINE` fields.
- **`src/agent/orchestrator.rs`** — Core agent setup. Creates a `rig` agent with Ollama client, registers tools, builds a system preamble with project context. Queries Ollama `/api/show` for context window size. Uses `Chat` trait with `Mutex<Vec<Message>>` for conversation history. `run_task()` sends prompts and optionally streams status updates to the TUI via an `mpsc` channel.
- **`src/agent/status.rs`** — `StatusInfo` (model, context window, token usage, tokens/sec) and `UsageHook` implementing `PromptHook` for tracking usage stats and tool call approval. Tool approval uses oneshot channels to communicate with the TUI.
- **`src/agent/context.rs`** — Gathers project context (file list capped at 200 entries via `ignore` crate walker, OS info, working directory) injected into the agent preamble.
- **`src/agent/tui/`** — Interactive terminal UI:
  - `mod.rs` — Main event loop using `tokio::select!` over terminal events and action channel. Handles tool approval modal (y/a/n keys), slash command autocomplete (Tab), and standard input.
  - `app.rs` — App state: message history, input textarea, scroll offset, welcome screen flag, pending tool approval, slash command definitions, actions enum including `ToolApproval` with oneshot response channel.
  - `ui.rs` — Rendering logic with `Theme` struct, welcome screen with pixel-art mascot, markdown-aware message rendering, configurable statusline, slash command dropdown, tool approval modal, dark color scheme.
- **`src/tools/`** — Agent tools implementing `rig::tool::Tool`:
  - `file.rs` — `ReadFile`, `WriteFile`, `ListDirectory` tools with workspace path sandboxing and async I/O (`tokio::fs`).
  - `shell.rs` — `ExecuteCommand` tool (runs shell commands via `tokio::process::Command`, scoped to workspace dir, with tracing).
  - `sandbox.rs` — Path validation utilities (`validate_path`, `validate_path_for_write`) that prevent directory traversal outside the workspace. Includes unit tests.

## Key Dependencies

- **`rig-core`** — LLM agent framework (tool registration, Chat trait, completion API, PromptHook for usage tracking and tool approval)
- **`ratatui` + `crossterm` + `tui-textarea`** — Terminal UI
- **`reqwest`** — HTTP client for Ollama `/api/show` metadata queries
- **`ignore`** — Gitignore-aware file walking for project context
- **`clap`** (derive) — CLI parsing
- **`tracing` + `tracing-appender`** — Logging (file-based in TUI mode)
- **`tokio`** — Async runtime (fs, process, sync)

## Tooling

- **mise** (`mise.toml`) — Manages Rust toolchain, cargo tools (nextest, audit, deny, machete), hk, pkl, taplo. Defines all project tasks.
- **hk** (`hk.pkl`) — Git hook manager using Pkl config. Runs formatters, linters, and checks on pre-commit/pre-push/commit-msg.

## Rust Edition

Uses Rust **2024 edition** with toolchain version **1.92.0** (pinned in `mise.toml`).
