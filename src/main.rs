use clap::Parser;
use notion_cli::{
    cli::{Cli, Commands},
    config::AppConfig,
    output::{
        print_append_result, print_blocks, print_created_page, print_page_details, print_pages,
        print_raw_json, print_search_results,
    },
    NotionClient,
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    let config = AppConfig::from_env()?;
    let client = NotionClient::new(config.notion_api_key)?;

    match cli.command {
        Commands::List { limit } => {
            let pages = client.list_pages(limit).await?;
            print_pages(&pages);
        }
        Commands::Get { page_id, json } => {
            if json {
                let page = client.get_page(&page_id).await?;
                print_raw_json(&page)?;
            } else {
                let page = client.get_page_summary(&page_id).await?;
                print_page_details(&page);
            }
        }
        Commands::Read { page_id, max_depth } => {
            let blocks = client.get_page_content(&page_id, max_depth).await?;
            print_blocks(&blocks, 0);
        }
        Commands::Search { query, limit } => {
            let pages = client.search(&query, limit).await?;
            print_search_results(&pages, &query);
        }
        Commands::Create {
            title,
            parent_page_id,
            content,
        } => {
            let page = client
                .create_page(&parent_page_id, &title, content.as_deref())
                .await?;
            print_created_page(&page);
        }
        Commands::Append { page_id, content } => {
            let blocks = client.append_paragraphs(&page_id, &content).await?;
            print_append_result(blocks.len(), &page_id);
        }
    }

    Ok(())
}
