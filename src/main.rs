use notion_cli::{
    cli::{Cli, Commands},
    client::get_api_key,
    client::NotionClient,
    Parser,
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    let api_key = get_api_key()?;
    let client = NotionClient::new(api_key);

    match cli.command {
        Commands::List { limit } => {
            let pages = client.list_pages(limit).await?;
            print_pages(&pages);
        }
        Commands::Get { page_id } => {
            let page = client.get_page(&page_id).await?;
            println!("{}", serde_json::to_string_pretty(&page)?);
        }
        Commands::Search { query } => {
            let pages = client.search(&query).await?;
            print_search_results(&pages, &query);
        }
    }

    Ok(())
}

fn print_pages(pages: &[notion_cli::NotionPage]) {
    if pages.is_empty() {
        println!("No pages found.");
        return;
    }

    println!("Found {} page(s):", pages.len());
    println!();
    for page in pages {
        println!("ID: {}", page.id);
        println!("Title: {}", page.title);
        println!("Created: {}", page.created_time);
        println!("Last Edited: {}", page.last_edited_time);
        println!();
    }
}

fn print_search_results(pages: &[notion_cli::NotionPage], query: &str) {
    if pages.is_empty() {
        println!("No pages found matching '{}'", query);
        return;
    }

    println!("Found {} page(s) matching '{}':", pages.len(), query);
    println!();
    for page in pages {
        println!("ID: {}", page.id);
        println!("Title: {}", page.title);
        println!();
    }
}
