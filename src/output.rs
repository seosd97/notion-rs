use crate::models::{NotionBlock, NotionPage};

pub fn print_pages(pages: &[NotionPage]) {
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
        if !page.url.is_empty() {
            println!("URL: {}", page.url);
        }
        println!();
    }
}

pub fn print_page_details(page: &NotionPage) {
    println!("ID: {}", page.id);
    println!("Title: {}", page.title);
    println!("Parent: {}", page.parent_kind);
    println!("Created: {}", page.created_time);
    println!("Last Edited: {}", page.last_edited_time);
    if !page.url.is_empty() {
        println!("URL: {}", page.url);
    }
}

pub fn print_raw_json(value: &serde_json::Value) -> anyhow::Result<()> {
    println!("{}", serde_json::to_string_pretty(value)?);
    Ok(())
}

pub fn print_created_page(page: &NotionPage) {
    println!("Created page:");
    println!("ID: {}", page.id);
    println!("Title: {}", page.title);
    println!("URL: {}", page.url);
}

pub fn print_append_result(block_count: usize, page_id: &str) {
    println!("Appended {} block(s) to {}", block_count, page_id);
}

pub fn print_search_results(pages: &[NotionPage], query: &str) {
    if pages.is_empty() {
        println!("No pages found matching '{}'", query);
        return;
    }

    println!("Found {} page(s) matching '{}':", pages.len(), query);
    println!();
    for page in pages {
        println!("ID: {}", page.id);
        println!("Title: {}", page.title);
        if !page.url.is_empty() {
            println!("URL: {}", page.url);
        }
        println!();
    }
}

pub fn print_blocks(blocks: &[NotionBlock], depth: usize) {
    if blocks.is_empty() && depth == 0 {
        println!("This page has no visible child blocks.");
        return;
    }

    for block in blocks {
        let indent = "  ".repeat(depth);
        let prefix = match block.block_type.as_str() {
            "heading_1" => "#",
            "heading_2" => "##",
            "heading_3" => "###",
            "bulleted_list_item" => "-",
            "numbered_list_item" => "1.",
            "to_do" => {
                if block.checked {
                    "[x]"
                } else {
                    "[ ]"
                }
            }
            "quote" => ">",
            "code" => "code:",
            "divider" => "",
            _ => "",
        };

        let line = if prefix.is_empty() {
            block.text.clone()
        } else if block.text.is_empty() {
            prefix.to_string()
        } else {
            format!("{prefix} {}", block.text)
        };

        println!("{indent}{line}");

        if !block.children.is_empty() {
            print_blocks(&block.children, depth + 1);
        }
    }
}
