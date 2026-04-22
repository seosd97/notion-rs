use notion_cli::NotionClient;
use serde_json::{json, Value};
use wiremock::matchers::{body_partial_json, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn make_client(server: &MockServer) -> NotionClient {
    NotionClient::with_base_url("test-token".to_string(), server.uri())
        .expect("client should build")
}

fn page_fixture(id: &str, title: &str) -> Value {
    json!({
        "id": id,
        "created_time": "2026-01-01T00:00:00.000Z",
        "last_edited_time": "2026-01-01T00:00:00.000Z",
        "url": format!("https://notion.so/{id}"),
        "parent": { "type": "page_id" },
        "properties": {
            "title": {
                "id": "title",
                "type": "title",
                "title": [{ "plain_text": title }]
            }
        }
    })
}

fn block_fixture(id: &str, text: &str, has_children: bool) -> Value {
    json!({
        "id": id,
        "type": "paragraph",
        "has_children": has_children,
        "paragraph": {
            "rich_text": [{ "plain_text": text }]
        }
    })
}

#[tokio::test]
async fn list_pages_follows_pagination_cursor() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/search"))
        .and(body_partial_json(
            json!({ "filter": { "property": "object", "value": "page" } }),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "results": [page_fixture("page-1", "First")],
            "has_more": true,
            "next_cursor": "cursor-1"
        })))
        .up_to_n_times(1)
        .expect(1)
        .mount(&server)
        .await;

    Mock::given(method("POST"))
        .and(path("/search"))
        .and(body_partial_json(json!({ "start_cursor": "cursor-1" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "results": [page_fixture("page-2", "Second")],
            "has_more": false,
            "next_cursor": null
        })))
        .expect(1)
        .mount(&server)
        .await;

    let client = make_client(&server);
    let pages = client.list_pages(None).await.expect("list_pages");

    assert_eq!(pages.len(), 2);
    assert_eq!(pages[0].id, "page-1");
    assert_eq!(pages[1].id, "page-2");
}

#[tokio::test]
async fn list_pages_truncates_to_limit() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/search"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "results": [
                page_fixture("page-1", "A"),
                page_fixture("page-2", "B"),
                page_fixture("page-3", "C")
            ],
            "has_more": true,
            "next_cursor": "should-not-be-used"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let client = make_client(&server);
    let pages = client.list_pages(Some(2)).await.expect("list_pages");

    assert_eq!(pages.len(), 2);
    assert_eq!(pages[0].id, "page-1");
    assert_eq!(pages[1].id, "page-2");
}

#[tokio::test]
async fn get_page_content_recurses_into_children_up_to_max_depth() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/blocks/root/children"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "results": [block_fixture("child-a", "parent block", true)],
            "has_more": false,
            "next_cursor": null
        })))
        .expect(1)
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/blocks/child-a/children"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "results": [block_fixture("grandchild", "nested block", false)],
            "has_more": false,
            "next_cursor": null
        })))
        .expect(1)
        .mount(&server)
        .await;

    let client = make_client(&server);
    let blocks = client
        .get_page_content("root", 2)
        .await
        .expect("get_page_content");

    assert_eq!(blocks.len(), 1);
    assert_eq!(blocks[0].id, "child-a");
    assert_eq!(blocks[0].children.len(), 1);
    assert_eq!(blocks[0].children[0].id, "grandchild");
}

#[tokio::test]
async fn get_page_content_stops_at_zero_depth() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/blocks/root/children"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "results": [block_fixture("child-a", "parent block", true)],
            "has_more": false,
            "next_cursor": null
        })))
        .expect(1)
        .mount(&server)
        .await;

    let client = make_client(&server);
    let blocks = client
        .get_page_content("root", 0)
        .await
        .expect("get_page_content");

    assert_eq!(blocks.len(), 1);
    assert_eq!(blocks[0].id, "child-a");
    assert!(blocks[0].children.is_empty());
}

#[tokio::test]
async fn rate_limited_error_surfaces_hint_and_status() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/search"))
        .respond_with(ResponseTemplate::new(429).set_body_json(json!({
            "message": "slow down"
        })))
        .mount(&server)
        .await;

    let client = make_client(&server);
    let error = client
        .list_pages(None)
        .await
        .expect_err("should fail with 429");

    assert_eq!(error.status(), Some(429));
    assert!(error.is_rate_limited());
    let message = error.to_string();
    assert!(message.contains("429"));
    assert!(message.contains("slow down"));
    assert!(message.contains("Retry in a moment"));
}

#[tokio::test]
async fn unauthorized_error_surfaces_api_key_hint() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/search"))
        .respond_with(ResponseTemplate::new(401).set_body_json(json!({
            "message": "invalid token"
        })))
        .mount(&server)
        .await;

    let client = make_client(&server);
    let error = client
        .list_pages(None)
        .await
        .expect_err("should fail with 401");

    assert_eq!(error.status(), Some(401));
    let message = error.to_string();
    assert!(message.contains("401"));
    assert!(message.contains("invalid token"));
    assert!(message.contains("Check NOTION_API_KEY"));
}
