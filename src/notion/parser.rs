use crate::error::{NotionError, Result};
use crate::models::{NotionBlock, NotionPage};
use serde_json::Value;

pub(crate) fn parse_page(page: &Value) -> Option<NotionPage> {
    let id = page.get("id")?.as_str()?.to_string();
    let created_time = page.get("created_time")?.as_str()?.to_string();
    let last_edited_time = page.get("last_edited_time")?.as_str()?.to_string();
    let title = extract_page_title(page);
    let url = page
        .get("url")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let parent_kind = page
        .get("parent")
        .and_then(|parent| parent.get("type"))
        .and_then(Value::as_str)
        .unwrap_or("unknown")
        .to_string();

    Some(NotionPage {
        id,
        created_time,
        last_edited_time,
        title,
        url,
        parent_kind,
    })
}

pub(crate) fn parse_block_list(json: &Value) -> Result<Vec<NotionBlock>> {
    let results = json["results"].as_array().ok_or_else(|| {
        NotionError::Parse("Invalid block response: results field missing or not an array".into())
    })?;

    Ok(results.iter().filter_map(parse_block).collect())
}

fn extract_page_title(page: &Value) -> String {
    let title_property = page
        .get("properties")
        .and_then(Value::as_object)
        .and_then(|properties| {
            properties.values().find_map(|property| {
                let prop_type = property.get("type").and_then(Value::as_str)?;
                if prop_type == "title" {
                    property.get("title").and_then(Value::as_array)
                } else {
                    None
                }
            })
        });

    rich_text_to_plain_text(title_property).unwrap_or_else(|| "Untitled".to_string())
}

fn parse_block(block: &Value) -> Option<NotionBlock> {
    let id = block.get("id")?.as_str()?.to_string();
    let block_type = block.get("type")?.as_str()?.to_string();
    let has_children = block
        .get("has_children")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let checked = block
        .get("to_do")
        .and_then(|todo| todo.get("checked"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let text = extract_block_text(block, &block_type);

    Some(NotionBlock {
        id,
        block_type,
        text,
        has_children,
        checked,
        children: Vec::new(),
    })
}

fn extract_block_text(block: &Value, block_type: &str) -> String {
    let block_data = block.get(block_type);

    match block_type {
        "child_page" => block_data
            .and_then(|value| value.get("title"))
            .and_then(Value::as_str)
            .unwrap_or("Untitled page")
            .to_string(),
        "divider" => "---".to_string(),
        "to_do" => rich_text_to_plain_text(
            block_data
                .and_then(|value| value.get("rich_text"))
                .and_then(Value::as_array),
        )
        .unwrap_or_default(),
        _ => rich_text_to_plain_text(
            block_data
                .and_then(|value| value.get("rich_text"))
                .and_then(Value::as_array),
        )
        .or_else(|| {
            rich_text_to_plain_text(
                block_data
                    .and_then(|value| value.get("caption"))
                    .and_then(Value::as_array),
            )
        })
        .unwrap_or_default(),
    }
}

fn rich_text_to_plain_text(items: Option<&Vec<Value>>) -> Option<String> {
    let parts: Vec<&str> = items?
        .iter()
        .filter_map(|item| item.get("plain_text").and_then(Value::as_str))
        .collect();

    if parts.is_empty() {
        None
    } else {
        Some(parts.join(""))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parse_page_supports_database_title_schema() {
        let page = json!({
            "id": "page-1",
            "created_time": "2026-01-01T00:00:00.000Z",
            "last_edited_time": "2026-01-01T00:00:00.000Z",
            "url": "https://notion.so/page-1",
            "parent": { "type": "data_source_id" },
            "properties": {
                "Name": {
                    "id": "title",
                    "type": "title",
                    "title": [
                        { "plain_text": "Project Alpha" }
                    ]
                }
            }
        });

        let parsed = parse_page(&page).expect("page should parse");
        assert_eq!(parsed.title, "Project Alpha");
        assert_eq!(parsed.parent_kind, "data_source_id");
    }

    #[test]
    fn parse_page_supports_plain_page_title_property() {
        let page = json!({
            "id": "page-2",
            "created_time": "2026-01-01T00:00:00.000Z",
            "last_edited_time": "2026-01-01T00:00:00.000Z",
            "properties": {
                "title": {
                    "id": "title",
                    "type": "title",
                    "title": [
                        { "plain_text": "Daily Notes" }
                    ]
                }
            }
        });

        let parsed = parse_page(&page).expect("page should parse");
        assert_eq!(parsed.title, "Daily Notes");
    }

    #[test]
    fn parse_page_defaults_missing_optional_fields() {
        let page = json!({
            "id": "page-3",
            "created_time": "2026-01-01T00:00:00.000Z",
            "last_edited_time": "2026-01-01T00:00:00.000Z",
            "properties": {}
        });

        let parsed = parse_page(&page).expect("page should parse");
        assert_eq!(parsed.title, "Untitled");
        assert_eq!(parsed.url, "");
        assert_eq!(parsed.parent_kind, "unknown");
    }

    #[test]
    fn parse_block_extracts_todo_state_and_text() {
        let block = json!({
            "id": "block-1",
            "type": "to_do",
            "has_children": false,
            "to_do": {
                "checked": true,
                "rich_text": [
                    { "plain_text": "Ship v1" }
                ]
            }
        });

        let parsed = parse_block(&block).expect("block should parse");
        assert_eq!(parsed.block_type, "to_do");
        assert!(parsed.checked);
        assert_eq!(parsed.text, "Ship v1");
    }

    #[test]
    fn parse_block_list_extracts_common_block_texts() {
        let response = json!({
            "results": [
                {
                    "id": "block-2",
                    "type": "paragraph",
                    "has_children": false,
                    "paragraph": {
                        "rich_text": [
                            { "plain_text": "Hello " },
                            { "plain_text": "world" }
                        ]
                    }
                },
                {
                    "id": "block-3",
                    "type": "child_page",
                    "has_children": true,
                    "child_page": {
                        "title": "Nested page"
                    }
                },
                {
                    "id": "block-4",
                    "type": "divider",
                    "has_children": false,
                    "divider": {}
                },
                {
                    "id": "block-5",
                    "type": "image",
                    "has_children": false,
                    "image": {
                        "caption": [
                            { "plain_text": "Diagram caption" }
                        ]
                    }
                }
            ]
        });

        let blocks = parse_block_list(&response).expect("block list should parse");

        assert_eq!(blocks.len(), 4);
        assert_eq!(blocks[0].text, "Hello world");
        assert_eq!(blocks[1].text, "Nested page");
        assert!(blocks[1].has_children);
        assert_eq!(blocks[2].text, "---");
        assert_eq!(blocks[3].text, "Diagram caption");
    }

    #[test]
    fn parse_block_list_rejects_missing_results_array() {
        let response = json!({ "object": "list" });

        let error = parse_block_list(&response).expect_err("missing results should fail");

        assert_eq!(
            error.to_string(),
            "Invalid block response: results field missing or not an array"
        );
    }
}
