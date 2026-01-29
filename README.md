# Notion CLI

A basic Notion CLI tool written in Rust for learning purposes.

## Features

- List pages from your Notion workspace
- Get detailed information about a specific page
- Search pages by query

## Installation

### Prerequisites

- Rust toolchain installed
- Notion API integration token

### Build

```bash
cargo build --release
```

The compiled binary will be available at `./target/release/notion-cli`

## Setup

1. Get your Notion API integration token from https://www.notion.so/my-integrations
2. Set the `NOTION_API_KEY` environment variable:

```bash
export NOTION_API_KEY=your_api_key_here
```

Or add it to your shell configuration file (`.zshrc`, `.bashrc`, etc.):

```bash
echo 'export NOTION_API_KEY=your_api_key_here' >> ~/.zshrc
source ~/.zshrc
```

## Usage

### List all pages

```bash
notion-cli list
```

List with limit:

```bash
notion-cli list --limit 5
```

### Get page details

```bash
notion-cli get <page_id>
```

Example:

```bash
notion-cli get 1a2b3c4d5e6f7g8h9i0j
```

### Search pages

```bash
notion-cli search <query>
```

Example:

```bash
notion-cli search "project notes"
```

## Project Structure

```
src/
├── main.rs       # Application entry point
├── lib.rs        # Library public interface
├── cli.rs        # CLI argument parsing
├── client.rs     # Notion API client
└── models.rs     # Data models
```

This modular structure follows Rust best practices for production applications.

## Development

This project demonstrates several Rust concepts:

- **Modular design** with separate modules for different concerns
- **Library & binary** separation
- **pub visibility** for module exports
- **Async programming** with `tokio`
- **HTTP client** with `reqwest`
- **Command-line argument parsing** with `clap`
- **Error handling** with `anyhow`
- **JSON serialization/deserialization** with `serde`
- **Struct and enum** definitions
- **Pattern matching** with `match`
- **Option and Result** types for safe error handling
- **Module system** with `use` statements

### Testing the library

```bash
# Test library build
cargo test --lib

# Run examples
cargo run --example <example_name>
```

### Code quality

```bash
# Lint with clippy
cargo clippy

# Format code
cargo fmt
```

## Documentation

For detailed documentation, see:

- **[QUICK_START.md](QUICK_START.md)** - Quick start guide (Korean)
- **[LEARNING_GUIDE.md](LEARNING_GUIDE.md)** - Detailed learning guide with Rust concepts (Korean)
- **[REFACTORING_GUIDE.md](REFACTORING_GUIDE.md)** - Refactoring patterns and best practices (Korean)
- **[NODEJS_VS_RUST.md](NODEJS_VS_RUST.md)** - Node.js vs Rust comparison guide (Korean)

## License

MIT
