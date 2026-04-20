# Notion CLI

A practical Rust CLI for reading and writing Notion pages.

The project still serves as a Rust learning exercise, but the current v1 goal is clear: provide a usable page-centric Notion workflow with a small and understandable codebase.

## Features

- List pages shared with the integration
- Search pages by keyword
- Inspect page metadata
- Read page blocks as formatted text
- Create a new page under a parent page
- Append paragraph blocks to an existing page

## Installation

### Prerequisites

- Rust toolchain
- Notion integration token
- Access to the pages you want to read or edit

### Build

```bash
cargo build --release
```

The binary will be available at `./target/release/notion-cli`.

## Setup

1. Create a Notion integration at https://www.notion.so/my-integrations
2. Share the relevant Notion pages with that integration
3. Export your token

```bash
export NOTION_API_KEY=your_api_key_here
```

Optional: export a default parent page ID for quick page creation.

```bash
export NOTION_PARENT_PAGE_ID=your_parent_page_id_here
```

Persist both in your shell config if needed:

```bash
echo 'export NOTION_API_KEY=your_api_key_here' >> ~/.zshrc
echo 'export NOTION_PARENT_PAGE_ID=your_parent_page_id_here' >> ~/.zshrc
source ~/.zshrc
```

## Usage

### List pages

```bash
notion-cli list
notion-cli list --limit 5
```

### Search pages

```bash
notion-cli search "project notes"
notion-cli search "meeting" --limit 10
```

### Get page metadata

```bash
notion-cli get <page_id>
notion-cli get <page_id> --json
```

### Read page content

```bash
notion-cli read <page_id>
notion-cli read <page_id> --max-depth 3
```

### Create a page

```bash
notion-cli create "Weekly Notes" --parent-page-id <page_id>
notion-cli create "Weekly Notes" --content $'Agenda\n\nAction items'
```

If `NOTION_PARENT_PAGE_ID` is set, `--parent-page-id` can be omitted.

### Append content

```bash
notion-cli append <page_id> "Follow-up item"
notion-cli append <page_id> $'First paragraph\n\nSecond paragraph'
```

## Commands

```text
list    List shared Notion pages
get     Retrieve page metadata
read    Read page content as formatted text
search  Search pages by title or content keywords
create  Create a new page under a parent page
append  Append paragraph blocks to an existing page
```

## Project Structure

```text
src/
├── main.rs       # CLI entry point and command dispatch
├── lib.rs        # Public library interface
├── cli.rs        # Command definitions
├── config.rs     # Environment and app configuration
├── client.rs     # Notion API client and transport flow
├── output.rs     # Terminal output formatting
├── models.rs     # Lightweight page/block models
└── notion/
    ├── mod.rs
    ├── parser.rs   # Notion response parsing
    └── requests.rs # Notion request body builders
```

## Notes and Limits

- v1 is intentionally page-centric. Database or data source management is not implemented yet.
- `read` recursively follows nested blocks, but it renders a simplified text view rather than a full-fidelity Notion export.
- `create` and `append` currently write paragraph blocks only.
- The client uses Notion API version `2026-03-11`.

## Development

```bash
cargo fmt
cargo test
cargo clippy --all-targets --all-features -- -D warnings
```

## Documentation

- **[QUICK_START.md](QUICK_START.md)** - Quick start guide (Korean)
- **[LEARNING_GUIDE.md](LEARNING_GUIDE.md)** - Updated learning guide (Korean)
- **[REFACTORING_GUIDE.md](REFACTORING_GUIDE.md)** - Historical refactoring notes (Korean)
- **[NODEJS_VS_RUST.md](NODEJS_VS_RUST.md)** - Node.js vs Rust comparison guide (Korean)
- **[agent.md](agent.md)** - Contributor notes, intent, and working rules

## License

MIT
