use crate::error::{NotionError, Result};
use serde_json::{json, Value};

pub(crate) fn page_search_body() -> Value {
    json!({
        "filter": {
            "property": "object",
            "value": "page"
        }
    })
}

pub(crate) fn search_body(query: &str) -> Value {
    json!({
        "query": query,
        "filter": {
            "property": "object",
            "value": "page"
        }
    })
}

pub(crate) fn create_page_body(parent_page_id: &str, title: &str, content: Option<&str>) -> Value {
    let mut body = json!({
        "parent": {
            "type": "page_id",
            "page_id": parent_page_id
        },
        "properties": {
            "title": build_title_property(title)
        }
    });

    if let Some(text) = content {
        let children = content_to_paragraph_blocks(text);
        if !children.is_empty() {
            body["children"] = Value::Array(children);
        }
    }

    body
}

pub(crate) fn append_paragraphs_body(content: &str) -> Result<Value> {
    let children = content_to_paragraph_blocks(content);
    if children.is_empty() {
        return Err(NotionError::InvalidInput(
            "Content is empty after trimming.".into(),
        ));
    }

    Ok(json!({ "children": children }))
}

fn build_title_property(title: &str) -> Value {
    json!([
        {
            "type": "text",
            "text": {
                "content": title
            }
        }
    ])
}

fn content_to_paragraph_blocks(content: &str) -> Vec<Value> {
    content
        .split("\n\n")
        .map(str::trim)
        .filter(|paragraph| !paragraph.is_empty())
        .map(|paragraph| {
            json!({
                "object": "block",
                "type": "paragraph",
                "paragraph": {
                    "rich_text": [
                        {
                            "type": "text",
                            "text": {
                                "content": paragraph
                            }
                        }
                    ]
                }
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_search_body_filters_pages_only() {
        let body = page_search_body();

        assert_eq!(body["filter"]["property"], "object");
        assert_eq!(body["filter"]["value"], "page");
    }

    #[test]
    fn search_body_includes_query_and_page_filter() {
        let body = search_body("project notes");

        assert_eq!(body["query"], "project notes");
        assert_eq!(body["filter"]["property"], "object");
        assert_eq!(body["filter"]["value"], "page");
    }

    #[test]
    fn append_paragraphs_body_splits_blank_lines() {
        let body = append_paragraphs_body("first paragraph\n\nsecond paragraph")
            .expect("body should be built");
        let children = body["children"].as_array().expect("children should exist");

        assert_eq!(children.len(), 2);
        assert_eq!(
            children[0]["paragraph"]["rich_text"][0]["text"]["content"],
            "first paragraph"
        );
    }

    #[test]
    fn append_paragraphs_body_rejects_empty_content() {
        let error = append_paragraphs_body(" \n\n ").expect_err("empty content should fail");
        assert_eq!(error.to_string(), "Content is empty after trimming.");
    }

    #[test]
    fn append_paragraphs_body_trims_and_ignores_blank_paragraphs() {
        let body = append_paragraphs_body("  first paragraph  \n\n\n  \n  second paragraph  ")
            .expect("body should be built");
        let children = body["children"].as_array().expect("children should exist");

        assert_eq!(children.len(), 2);
        assert_eq!(
            children[0]["paragraph"]["rich_text"][0]["text"]["content"],
            "first paragraph"
        );
        assert_eq!(
            children[1]["paragraph"]["rich_text"][0]["text"]["content"],
            "second paragraph"
        );
    }

    #[test]
    fn create_page_body_builds_parent_title_and_content() {
        let body = create_page_body("parent-1", "Weekly Notes", Some("Agenda\n\nAction items"));

        assert_eq!(body["parent"]["page_id"], "parent-1");
        assert_eq!(
            body["properties"]["title"][0]["text"]["content"],
            "Weekly Notes"
        );

        let children = body["children"].as_array().expect("children should exist");
        assert_eq!(children.len(), 2);
        assert_eq!(
            children[0]["paragraph"]["rich_text"][0]["text"]["content"],
            "Agenda"
        );
        assert_eq!(
            children[1]["paragraph"]["rich_text"][0]["text"]["content"],
            "Action items"
        );
    }

    #[test]
    fn create_page_body_omits_children_for_empty_content() {
        let body = create_page_body("parent-1", "Empty Page", Some(" \n\n "));

        assert_eq!(body["parent"]["page_id"], "parent-1");
        assert!(body.get("children").is_none());
    }

    #[test]
    fn create_page_body_omits_children_without_content() {
        let body = create_page_body("parent-1", "Empty Page", None);

        assert_eq!(body["parent"]["page_id"], "parent-1");
        assert_eq!(
            body["properties"]["title"][0]["text"]["content"],
            "Empty Page"
        );
        assert!(body.get("children").is_none());
    }
}
