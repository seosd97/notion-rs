# Node.js vs Rust

This document explains the current `notion-rs` project from a Node.js developer's perspective.

It focuses on how familiar Node.js concepts map to this Rust CLI, not on generic language comparison.

## Package and Project Files

Node.js projects usually revolve around:

```text
package.json
package-lock.json
src/
node_modules/
```

This Rust project revolves around:

```text
Cargo.toml
Cargo.lock
src/
target/
```

The rough mapping:

| Node.js | Rust |
| --- | --- |
| `package.json` | `Cargo.toml` |
| `package-lock.json` | `Cargo.lock` |
| `node_modules/` | Cargo registry cache and `target/` build output |
| `npm install` | `cargo build` |
| `npm test` | `cargo test` |
| `npm run lint` | `cargo clippy` |
| `npm run format` | `cargo fmt` |

## Running Commands

In Node.js, a CLI might be run through npm:

```bash
npm run start -- list --limit 5
```

In this Rust project:

```bash
cargo run -- list --limit 5
```

The `--` separates Cargo arguments from application arguments.

For release builds:

```bash
cargo build --release
./target/release/notion-cli list --limit 5
```

## Dependencies

Node.js dependencies are declared in `package.json`.

Rust dependencies are declared in `Cargo.toml`:

```toml
[dependencies]
clap = { version = "4.5", features = ["derive", "env"] }
reqwest = { version = "0.12", features = ["json"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
tokio = { version = "1.0", features = ["full"] }
anyhow = "1.0"
```

The project equivalents:

| Purpose | Node.js common choice | This Rust project |
| --- | --- | --- |
| CLI parsing | `commander`, `yargs` | `clap` |
| HTTP client | `fetch`, `axios`, `got` | `reqwest` |
| JSON parsing | built-in `JSON` | `serde_json` |
| Async runtime | Node event loop | `tokio` |
| Error propagation | `throw`, `try/catch` | `Result`, `?`, `anyhow` |

## Entry Point

In a Node.js CLI, `src/index.ts` might parse arguments and call command handlers.

In this Rust project, `src/main.rs` plays that role.

The flow is:

```text
Cli::parse()
-> AppConfig::from_env()
-> NotionClient::new(...)
-> match command
-> print output
```

The `#[tokio::main]` attribute starts the async runtime, similar to having an async top-level command runner in Node.js.

## CLI Definitions

Node.js example with `commander`:

```js
program
  .command('search <query>')
  .option('-l, --limit <number>')
  .action(async (query, options) => {
    await search(query, options.limit);
  });
```

In this Rust project, `src/cli.rs` declares the command shape with types:

```rust
pub enum Commands {
    Search {
        query: String,
        limit: Option<u32>,
    },
}
```

The key difference is that Rust puts more validation and shape information into types. For example, `Option<u32>` clearly means the limit may be absent.

## Configuration

Node.js often reads environment variables directly:

```js
const token = process.env.NOTION_API_KEY;
```

This Rust project centralizes global configuration in `src/config.rs`:

```rust
pub struct AppConfig {
    pub notion_api_key: String,
}
```

That keeps environment access out of the Notion client and command flow.

## HTTP Client

A Node.js implementation might have one file that does:

```js
const response = await fetch(`${baseUrl}/search`, {
  method: 'POST',
  headers,
  body: JSON.stringify(body),
});
```

The Rust equivalent is in `src/client.rs` using `reqwest`.

Important Rust differences:

- Most fallible operations return `Result`.
- `?` returns early on error.
- JSON parsing is explicit.
- Async calls require `.await`.

## Request Builders

In Node.js, it is common to inline request bodies:

```js
const body = {
  query,
  filter: { property: 'object', value: 'page' },
};
```

This project puts that logic in `src/notion/requests.rs`.

That makes request generation easier to test without calling the Notion API.

## Response Parsing

JavaScript often reads nested response values dynamically:

```js
const title = page.properties.Name.title[0].plain_text;
```

This Rust project still uses `serde_json::Value` for v1, but wraps the dynamic access in parser functions.

The parser avoids hardcoding `Name` and instead finds the property where `type == "title"`.

That is a practical compromise:

- less code than full DTOs
- safer than spreading dynamic JSON access everywhere
- easy to replace with typed DTOs later

## Error Handling

Node.js:

```js
try {
  await run();
} catch (error) {
  console.error(error);
  process.exit(1);
}
```

Rust:

```rust
async fn main() -> anyhow::Result<()> {
    run().await?;
    Ok(())
}
```

In this project, Notion API errors are shaped in `client.rs` so common cases include useful hints:

- `401`: check `NOTION_API_KEY`
- `403`: check integration permissions and page sharing
- `404`: check page or block ID
- `429`: retry later

## Testing

Node.js tests might use Jest or Vitest.

Rust uses the built-in test runner:

```bash
cargo test
```

Tests live next to the code under `#[cfg(test)] mod tests`.

This project currently tests:

- CLI parsing
- request body generation
- response parsing
- error hint generation

No live Notion API calls are required for the current tests.

## Formatting and Linting

Node.js:

```bash
npm run format
npm run lint
```

Rust:

```bash
cargo fmt
cargo clippy --all-targets --all-features -- -D warnings
```

`cargo fmt` is the standard formatter. `clippy` is the linter.

## Mental Model

If you are coming from Node.js, read this project as:

```text
main.rs             ~= index.ts
cli.rs              ~= commander/yargs command definitions
config.rs           ~= env/config module
client.rs           ~= API service class
notion/requests.rs  ~= request factory helpers
notion/parser.rs    ~= response mapper helpers
output.rs           ~= console rendering helpers
models.rs           ~= shared TypeScript interfaces
```

The biggest difference is that Rust makes data ownership, error handling, and optional values explicit in the type system.

## Practical Takeaway

This project is a good Rust learning bridge for Node.js developers because it has familiar CLI/API concerns but uses Rust-native tools:

- `clap` instead of `commander`
- `reqwest` instead of `fetch` or `axios`
- `Result` instead of exceptions
- `Option` instead of `undefined`
- `cargo test` instead of Jest/Vitest
- explicit modules instead of implicit file imports
