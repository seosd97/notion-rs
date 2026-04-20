pub use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "notion-cli")]
#[command(about = "A practical Notion CLI for reading and writing pages", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// List shared Notion pages
    List {
        /// Maximum number of pages to return
        #[arg(short, long, value_parser = clap::value_parser!(u32).range(1..))]
        limit: Option<u32>,
    },
    /// Retrieve page metadata
    Get {
        /// Page ID
        page_id: String,
        /// Print raw JSON instead of the summarized view
        #[arg(long)]
        json: bool,
    },
    /// Read page content as formatted text
    Read {
        /// Page ID
        page_id: String,
        /// Recursion depth for nested blocks
        #[arg(long, default_value_t = 2)]
        max_depth: u8,
    },
    /// Search pages by title or content keywords
    Search {
        /// Search query
        query: String,
        /// Maximum number of pages to return
        #[arg(short, long, value_parser = clap::value_parser!(u32).range(1..))]
        limit: Option<u32>,
    },
    /// Create a new page under a parent page
    Create {
        /// New page title
        title: String,
        /// Parent page ID. Falls back to NOTION_PARENT_PAGE_ID when omitted.
        #[arg(long, env = "NOTION_PARENT_PAGE_ID")]
        parent_page_id: String,
        /// Optional page body. Blank lines become separate paragraphs.
        #[arg(long)]
        content: Option<String>,
    },
    /// Append paragraph blocks to an existing page
    Append {
        /// Page ID
        page_id: String,
        /// Content to append. Blank lines become separate paragraphs.
        content: String,
    },
}
