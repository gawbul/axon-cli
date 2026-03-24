# axon-cli

An autonomous agentic workflow CLI tool for systems engineering, powered by a local [Ollama](https://ollama.com/) LLM. Axon features an AI agent that can read/write files and execute shell commands, with both a one-shot task runner and an interactive TUI chat interface.

## Features

- **Interactive TUI Chat** — Terminal UI with markdown rendering, pixel-art mascot welcome screen, and dark color scheme
- **One-shot Task Runner** — Run a single prompt and get a response without entering the TUI
- **Local LLM via Ollama** — No cloud API keys required; runs against your local Ollama instance
- **File & Shell Tools** — The agent can read/write files and execute shell commands, sandboxed to the workspace directory
- **Tool Approval** — Prompted before tool execution with options to allow once (`y`), allow for the session (`a`), or deny (`n`)
- **Configurable Statusline** — Displays model name, context window size, token usage, and tokens/sec
- **Slash Commands** — `/clear`, `/help`, `/exit`, `/quit` with Tab autocomplete
- **Conversation History** — Maintains context across messages within a session

## Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) 1.92.0+
- [Ollama](https://ollama.com/) running locally (or remotely)
- A model pulled in Ollama (e.g. `ollama pull llama3.1`)

## Installation

```bash
# Clone and build
git clone https://github.com/gawbul/axon-cli.git
cd axon-cli
cargo build --release

# The binary is at target/release/axon
```

If you use [mise](https://mise.jdx.dev/):

```bash
mise run build:release
```

## Usage

```bash
# Launch interactive TUI chat (default)
axon

# Explicit chat mode
axon chat

# Run a one-shot task
axon run -t "List all Rust files in this project"
```

## Configuration

Settings are loaded from JSON files, with local taking precedence over global. Environment variables take precedence over both.

| Setting           | Env Variable      | Default                                 | Description                        |
| ----------------- | ----------------- | --------------------------------------- | ---------------------------------- |
| `OLLAMA_ENDPOINT` | `OLLAMA_ENDPOINT` | `http://localhost:11434`                | Ollama API base URL                |
| `OLLAMA_MODEL`    | `OLLAMA_MODEL`    | `llama3.1`                              | Model to use                       |
| `WORKSPACE_DIR`   | `WORKSPACE_DIR`   | Current directory                       | Workspace root for tool sandboxing |
| `STATUSLINE`      | —                 | `["model", "context", "tokens", "tps"]` | Statusline fields to display       |

Config file locations:

- **Local** (project): `.axon/settings.json`
- **Global** (user): `~/.axon/settings.json`

Example `.axon/settings.json`:

```json
{
  "OLLAMA_ENDPOINT": "http://localhost:11434",
  "OLLAMA_MODEL": "llama3.1"
}
```

## Development

The project uses [mise](https://mise.jdx.dev/) for tool management and task running:

```bash
mise run build           # Build (debug)
mise run test            # Run tests with nextest
mise run lint            # Clippy with warnings as errors
mise run fmt             # Format code
mise run check           # All checks (fmt, lint, test, audit, hk)
```

Standard cargo commands also work:

```bash
cargo build
cargo test
cargo clippy
cargo fmt
```

## License

See [LICENSE](LICENSE) for details.
