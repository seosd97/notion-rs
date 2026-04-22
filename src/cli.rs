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
    #[command(about = "List shared Notion pages")]
    List {
        #[arg(short, long, help = "Maximum number of pages to return", value_parser = clap::value_parser!(u32).range(1..))]
        limit: Option<u32>,
    },
    #[command(about = "Retrieve page metadata")]
    Get {
        #[arg(help = "Page ID")]
        page_id: String,
        #[arg(long, help = "Print raw JSON instead of the summarized view")]
        json: bool,
    },
    #[command(about = "Read page content as formatted text")]
    Read {
        #[arg(help = "Page ID")]
        page_id: String,
        #[arg(long, default_value_t = 2, help = "Recursion depth for nested blocks")]
        max_depth: u8,
    },
    #[command(about = "Search pages by title or content keywords")]
    Search {
        #[arg(help = "Search query")]
        query: String,
        #[arg(short, long, help = "Maximum number of pages to return", value_parser = clap::value_parser!(u32).range(1..))]
        limit: Option<u32>,
    },
    #[command(about = "Create a new page under a parent page")]
    Create {
        #[arg(help = "New page title")]
        title: String,
        #[arg(
            long,
            env = "NOTION_PARENT_PAGE_ID",
            help = "Parent page ID. Falls back to NOTION_PARENT_PAGE_ID when omitted"
        )]
        parent_page_id: String,
        #[arg(
            long,
            help = "Optional page body. Blank lines become separate paragraphs"
        )]
        content: Option<String>,
    },
    #[command(about = "Append paragraph blocks to an existing page")]
    Append {
        #[arg(help = "Page ID")]
        page_id: String,
        #[arg(help = "Content to append. Blank lines become separate paragraphs")]
        content: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_accepts_positive_limit() {
        let cli = Cli::try_parse_from(["notion-cli", "list", "--limit", "5"])
            .expect("list command should parse");

        match cli.command {
            Commands::List { limit } => assert_eq!(limit, Some(5)),
            _ => panic!("expected list command"),
        }
    }

    #[test]
    fn list_rejects_zero_limit() {
        let error = match Cli::try_parse_from(["notion-cli", "list", "--limit", "0"]) {
            Ok(_) => panic!("zero limit should fail"),
            Err(error) => error,
        };

        assert!(error.to_string().contains("invalid value '0'"));
    }

    #[test]
    fn read_uses_default_depth() {
        let cli = Cli::try_parse_from(["notion-cli", "read", "page-1"]).expect("read should parse");

        match cli.command {
            Commands::Read { page_id, max_depth } => {
                assert_eq!(page_id, "page-1");
                assert_eq!(max_depth, 2);
            }
            _ => panic!("expected read command"),
        }
    }

    #[test]
    fn create_uses_parent_page_id_from_env() {
        let previous = std::env::var_os("NOTION_PARENT_PAGE_ID");
        std::env::set_var("NOTION_PARENT_PAGE_ID", "env-parent");

        let cli = Cli::try_parse_from(["notion-cli", "create", "Weekly Notes"])
            .expect("create should parse with env parent");

        match previous {
            Some(value) => std::env::set_var("NOTION_PARENT_PAGE_ID", value),
            None => std::env::remove_var("NOTION_PARENT_PAGE_ID"),
        }

        match cli.command {
            Commands::Create {
                title,
                parent_page_id,
                content,
            } => {
                assert_eq!(title, "Weekly Notes");
                assert_eq!(parent_page_id, "env-parent");
                assert_eq!(content, None);
            }
            _ => panic!("expected create command"),
        }
    }

    #[test]
    fn append_parses_page_id_and_content() {
        let cli = Cli::try_parse_from(["notion-cli", "append", "page-1", "hello"])
            .expect("append should parse");

        match cli.command {
            Commands::Append { page_id, content } => {
                assert_eq!(page_id, "page-1");
                assert_eq!(content, "hello");
            }
            _ => panic!("expected append command"),
        }
    }
}
