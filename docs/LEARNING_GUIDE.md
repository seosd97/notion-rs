# Learning Guide

This guide explains the current `notion-rs` structure as a small, practical Rust CLI.

The project is intentionally not a large framework-style application. It keeps the codebase small while separating the parts that change for different reasons: CLI parsing, configuration, HTTP transport, Notion request builders, Notion response parsing, output formatting, and lightweight models.

## Current Scope

The v1 scope is page-centric:

- `list`: list pages shared with the integration
- `search`: search shared pages
- `get`: retrieve page metadata
- `read`: read page child blocks as text
- `create`: create a child page under a parent page
- `append`: append paragraph blocks to an existing page

Database and data source management are intentionally outside v1.

## Project Layout

```text
src/
├── main.rs
├── lib.rs
├── cli.rs
├── config.rs
├── client.rs
├── output.rs
├── models.rs
└── notion/
    ├── mod.rs
    ├── parser.rs
    └── requests.rs
```

## File Responsibilities

- `main.rs` wires the app together. It parses the CLI, loads config, creates the client, dispatches commands, and delegates output.
- `cli.rs` defines the command-line interface with `clap`.
- `config.rs` owns environment-based configuration such as `NOTION_API_KEY` and the Notion API version.
- `client.rs` owns HTTP transport, pagination, recursive block retrieval, and API error shaping.
- `notion/requests.rs` builds Notion request bodies.
- `notion/parser.rs` converts Notion JSON responses into internal models.
- `output.rs` formats terminal output.
- `models.rs` defines the small internal models used by the CLI.
- `lib.rs` exposes the public library surface used by the binary.

## Data Flow

```text
CLI args
-> main.rs
-> AppConfig
-> NotionClient
-> notion::requests
-> Notion API
-> notion::parser
-> models
-> output
```

This keeps the command path easy to follow while still avoiding one large `client.rs` that does everything.

## CLI Design

`cli.rs` uses `clap` derive macros. The command enum is the source of truth for the CLI shape.

Important choices:

- `--limit` rejects `0` at parse time.
- `read` defaults to `--max-depth 2`.
- `create --parent-page-id` can fall back to `NOTION_PARENT_PAGE_ID`.
- Help text is kept in `clap` attributes rather than separate comments.

## Configuration

`config.rs` keeps environment access out of the rest of the app.

`AppConfig::from_env()` currently loads:

- `NOTION_API_KEY`

The optional `NOTION_PARENT_PAGE_ID` is handled by `clap` for the `create` command because it is command-specific input rather than global app config.

## Notion Client

`NotionClient` is responsible for API flow:

- setting default headers
- sending requests
- reading response bodies
- converting non-2xx responses into useful errors
- following search pagination
- following block child pagination
- recursively reading nested blocks

It intentionally does not build every request body itself and does not parse every response itself. Those responsibilities live in `notion/requests.rs` and `notion/parser.rs`.

## Request Builders

`notion/requests.rs` contains pure functions that produce JSON bodies.

Examples:

- `page_search_body()`
- `search_body(query)`
- `create_page_body(parent_page_id, title, content)`
- `append_paragraphs_body(content)`

These are easy to test because they do not touch the network.

The v1 write model only supports paragraph blocks. Blank lines split content into multiple paragraphs, and whitespace-only paragraphs are ignored.

## Response Parsing

`notion/parser.rs` converts JSON into `NotionPage` and `NotionBlock`.

The page title parser intentionally does not assume the title property is named `Name`. It scans for a property whose Notion `type` is `title`. This makes the parser work across different databases and plain pages.

The block parser supports a simplified text representation for common blocks:

- rich text blocks such as paragraphs and headings
- to-do blocks, including checked state
- child pages
- dividers
- captions for media-like blocks

Unsupported blocks are still represented with their block type and empty text when enough metadata exists.

## Models

`models.rs` defines lightweight CLI-facing models rather than full Notion API DTOs.

```rust
pub struct NotionPage {
    pub id: String,
    pub created_time: String,
    pub last_edited_time: String,
    pub title: String,
    pub url: String,
    pub parent_kind: String,
}

pub struct NotionBlock {
    pub id: String,
    pub block_type: String,
    pub text: String,
    pub has_children: bool,
    pub checked: bool,
    pub children: Vec<NotionBlock>,
}
```

This keeps the code approachable. Full typed DTOs can be added later if the Notion surface grows.

## Tests

The current tests are pure unit tests. They intentionally avoid live Notion API calls.

Covered areas:

- CLI parsing and validation
- request body generation
- page title fallback behavior
- block parsing behavior
- API error message hints

Run:

```bash
cargo test
```

The test suite is designed to protect behavior that is easy to break while keeping the setup fast and deterministic.

## Why Not Add More Architecture Yet?

The next large step would be adding a `commands/` layer and typed Notion DTOs. That is useful when the app grows, but premature for v1.

Current structure is a pragmatic middle ground:

- small enough for learning
- separated enough for maintenance
- testable without network access
- ready for future command-level refactoring

## Good Next Exercises

- Add a `commands/` module and move the `match` arms out of `main.rs`.
- Add file input for `create` and `append`.
- Add more block renderers.
- Add HTTP mocking around pagination.
- Add a `--json` output mode for `list`, `search`, and `read`.
