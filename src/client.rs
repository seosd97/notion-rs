use crate::{
    config::{API_BASE_URL, NOTION_VERSION},
    models::{NotionBlock, NotionPage},
    notion::{
        parser::{parse_block_list, parse_page},
        requests::{append_paragraphs_body, create_page_body, page_search_body, search_body},
    },
};
use reqwest::header;
use serde_json::Value;

pub use crate::config::get_api_key;

pub struct NotionClient {
    client: reqwest::Client,
}

impl NotionClient {
    pub fn new(api_key: String) -> anyhow::Result<Self> {
        let mut headers = header::HeaderMap::new();
        headers.insert(
            "Authorization",
            header::HeaderValue::from_str(&format!("Bearer {}", api_key))?,
        );
        headers.insert(
            "Notion-Version",
            header::HeaderValue::from_static(NOTION_VERSION),
        );
        headers.insert(
            "Content-Type",
            header::HeaderValue::from_static("application/json"),
        );

        let client = reqwest::Client::builder()
            .default_headers(headers)
            .build()?;

        Ok(NotionClient { client })
    }

    pub async fn list_pages(&self, limit: Option<u32>) -> anyhow::Result<Vec<NotionPage>> {
        self.search_api(page_search_body(), limit).await
    }

    pub async fn get_page(&self, page_id: &str) -> anyhow::Result<serde_json::Value> {
        let url = format!("{}/pages/{}", API_BASE_URL, page_id);
        self.send_json(self.client.get(url)).await
    }

    pub async fn get_page_summary(&self, page_id: &str) -> anyhow::Result<NotionPage> {
        let page = self.get_page(page_id).await?;
        parse_page(&page).ok_or_else(|| anyhow::anyhow!("Unable to parse page {}", page_id))
    }

    pub async fn get_page_content(
        &self,
        page_id: &str,
        max_depth: u8,
    ) -> anyhow::Result<Vec<NotionBlock>> {
        self.get_block_children(page_id, max_depth).await
    }

    pub async fn search(&self, query: &str, limit: Option<u32>) -> anyhow::Result<Vec<NotionPage>> {
        self.search_api(search_body(query), limit).await
    }

    pub async fn create_page(
        &self,
        parent_page_id: &str,
        title: &str,
        content: Option<&str>,
    ) -> anyhow::Result<NotionPage> {
        let body = create_page_body(parent_page_id, title, content);
        let url = format!("{}/pages", API_BASE_URL);
        let page = self.send_json(self.client.post(url).json(&body)).await?;

        parse_page(&page).ok_or_else(|| anyhow::anyhow!("Unable to parse created page response"))
    }

    pub async fn append_paragraphs(
        &self,
        block_id: &str,
        content: &str,
    ) -> anyhow::Result<Vec<NotionBlock>> {
        let body = append_paragraphs_body(content)?;
        let url = format!("{}/blocks/{}/children", API_BASE_URL, block_id);
        let json = self.send_json(self.client.patch(url).json(&body)).await?;

        parse_block_list(&json)
    }

    async fn search_api(
        &self,
        mut body: Value,
        limit: Option<u32>,
    ) -> anyhow::Result<Vec<NotionPage>> {
        let url = format!("{}/search", API_BASE_URL);
        let mut pages = Vec::new();
        let mut remaining = limit.unwrap_or(u32::MAX);
        let mut next_cursor: Option<String> = None;

        loop {
            let page_size = remaining.min(100);
            body["page_size"] = Value::Number(page_size.into());

            match next_cursor.take() {
                Some(cursor) => body["start_cursor"] = Value::String(cursor),
                None => {
                    if let Some(object) = body.as_object_mut() {
                        object.remove("start_cursor");
                    }
                }
            }

            let json = self.send_json(self.client.post(&url).json(&body)).await?;
            let results = json["results"].as_array().ok_or_else(|| {
                anyhow::anyhow!("Invalid response: results field missing or not an array")
            })?;

            pages.extend(results.iter().filter_map(parse_page));

            if let Some(limit) = limit {
                if pages.len() as u32 >= limit {
                    pages.truncate(limit as usize);
                    break;
                }
            }

            let has_more = json["has_more"].as_bool().unwrap_or(false);
            next_cursor = json["next_cursor"]
                .as_str()
                .map(std::string::ToString::to_string);

            if !has_more || next_cursor.is_none() {
                break;
            }

            remaining = remaining.saturating_sub(results.len() as u32);
        }

        Ok(pages)
    }

    async fn get_block_children(
        &self,
        block_id: &str,
        remaining_depth: u8,
    ) -> anyhow::Result<Vec<NotionBlock>> {
        let url = format!("{}/blocks/{}/children", API_BASE_URL, block_id);
        let mut next_cursor: Option<String> = None;
        let mut all_blocks = Vec::new();

        loop {
            let mut request = self.client.get(&url).query(&[("page_size", "100")]);
            if let Some(cursor) = next_cursor.as_deref() {
                request = request.query(&[("start_cursor", cursor)]);
            }

            let json = self.send_json(request).await?;
            let mut blocks = parse_block_list(&json)?;

            if remaining_depth > 0 {
                for block in &mut blocks {
                    if block.has_children {
                        block.children = Box::pin(
                            self.get_block_children(&block.id, remaining_depth.saturating_sub(1)),
                        )
                        .await?;
                    }
                }
            }

            all_blocks.extend(blocks);

            let has_more = json["has_more"].as_bool().unwrap_or(false);
            next_cursor = json["next_cursor"]
                .as_str()
                .map(std::string::ToString::to_string);

            if !has_more || next_cursor.is_none() {
                break;
            }
        }

        Ok(all_blocks)
    }

    async fn send_json(
        &self,
        request: reqwest::RequestBuilder,
    ) -> anyhow::Result<serde_json::Value> {
        let response = request.send().await?;
        let status = response.status();
        let body = response.text().await?;

        if !status.is_success() {
            return Err(build_api_error(status, &body));
        }

        serde_json::from_str(&body)
            .map_err(|error| anyhow::anyhow!("Failed to parse Notion response: {error}"))
    }
}

fn build_api_error(status: reqwest::StatusCode, body: &str) -> anyhow::Error {
    let parsed = serde_json::from_str::<Value>(body).ok();
    let api_message = parsed
        .as_ref()
        .and_then(|value| value.get("message"))
        .and_then(Value::as_str)
        .unwrap_or(body);

    let hint = match status.as_u16() {
        401 => "Check NOTION_API_KEY.",
        403 => "Check the integration capabilities and ensure the target page is shared with the integration.",
        404 => "Check that the page or block ID exists and is shared with the integration.",
        429 => "You hit the Notion API rate limit. Retry in a moment.",
        _ => "Review the Notion API response for details.",
    };

    anyhow::anyhow!("Notion API error ({}): {} {}", status, api_message, hint)
}

#[cfg(test)]
mod tests {
    use super::*;
    use reqwest::StatusCode;

    #[test]
    fn build_api_error_uses_json_message_and_permission_hint() {
        let error = build_api_error(
            StatusCode::FORBIDDEN,
            r#"{"message":"insufficient permission"}"#,
        );
        let message = error.to_string();

        assert!(message.contains("403 Forbidden"));
        assert!(message.contains("insufficient permission"));
        assert!(message.contains("target page is shared with the integration"));
    }

    #[test]
    fn build_api_error_falls_back_to_raw_body() {
        let error = build_api_error(StatusCode::TOO_MANY_REQUESTS, "rate limit exceeded");
        let message = error.to_string();

        assert!(message.contains("429 Too Many Requests"));
        assert!(message.contains("rate limit exceeded"));
        assert!(message.contains("Retry in a moment"));
    }

    #[test]
    fn build_api_error_includes_auth_hint() {
        let error = build_api_error(StatusCode::UNAUTHORIZED, r#"{"message":"invalid token"}"#);
        let message = error.to_string();

        assert!(message.contains("401 Unauthorized"));
        assert!(message.contains("invalid token"));
        assert!(message.contains("Check NOTION_API_KEY"));
    }

    #[test]
    fn build_api_error_includes_missing_resource_hint() {
        let error = build_api_error(StatusCode::NOT_FOUND, r#"{"message":"not found"}"#);
        let message = error.to_string();

        assert!(message.contains("404 Not Found"));
        assert!(message.contains("not found"));
        assert!(message.contains("page or block ID exists"));
    }
}
