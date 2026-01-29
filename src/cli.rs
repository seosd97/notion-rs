pub use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "notion-cli")]
#[command(about = "A basic Notion CLI tool", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    List {
        #[arg(short, long)]
        limit: Option<u32>,
    },
    Get {
        page_id: String,
    },
    Search {
        query: String,
    },
}
