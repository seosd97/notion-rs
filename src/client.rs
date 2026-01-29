use crate::models::NotionPage;
use reqwest::header;
use std::env;

pub struct NotionClient {
    client: reqwest::Client,
}

impl NotionClient {
    pub fn new(api_key: String) -> Self {
        let mut headers = header::HeaderMap::new();
        headers.insert(
            "Authorization",
            header::HeaderValue::from_str(&format!("Bearer {}", api_key)).unwrap(),
        );
        headers.insert(
            "Notion-Version",
            header::HeaderValue::from_static("2022-06-28"),
        );
        headers.insert(
            "Content-Type",
            header::HeaderValue::from_static("application/json"),
        );

        let client = reqwest::Client::builder()
            .default_headers(headers)
            .build()
            .unwrap();

        NotionClient { client }
    }

    pub async fn list_pages(&self, limit: Option<u32>) -> anyhow::Result<Vec<NotionPage>> {
        let mut body = serde_json::json!({
            "filter": {
                "property": "object",
                "value": "page"
            }
        });

        if let Some(l) = limit {
            body["page_size"] = serde_json::Value::Number(l.into());
        }

        self.search_api(body).await
    }

    pub async fn get_page(&self, page_id: &str) -> anyhow::Result<serde_json::Value> {
        let url = format!("https://api.notion.com/v1/pages/{}", page_id);

        let response = self.client.get(&url).send().await?;

        if !response.status().is_success() {
            let error_text = response.text().await?;
            return Err(anyhow::anyhow!("API error: {}", error_text));
        }

        let page: serde_json::Value = response.json().await?;
        Ok(page)
    }

    pub async fn search(&self, query: &str) -> anyhow::Result<Vec<NotionPage>> {
        let body = serde_json::json!({
            "query": query
        });

        self.search_api(body).await
    }

    async fn search_api(&self, body: serde_json::Value) -> anyhow::Result<Vec<NotionPage>> {
        let url = "https://api.notion.com/v1/search";

        let response = self.client.post(url).json(&body).send().await?;

        if !response.status().is_success() {
            let error_text = response.text().await?;
            return Err(anyhow::anyhow!("API error: {}", error_text));
        }

        let json: serde_json::Value = response.json().await?;
        let results = json["results"].as_array().ok_or_else(|| {
            anyhow::anyhow!("Invalid response: results field missing or not an array")
        })?;

        let pages: Vec<NotionPage> = results.iter().filter_map(parse_page).collect();

        Ok(pages)
    }
}

fn parse_page(page: &serde_json::Value) -> Option<NotionPage> {
    let id = page.get("id")?.as_str()?.to_string();
    let created_time = page.get("created_time")?.as_str()?.to_string();
    let last_edited_time = page.get("last_edited_time")?.as_str()?.to_string();

    let title = page
        .get("properties")
        .and_then(|props| props.get("Name"))
        .and_then(|name| name.get("title"))
        .and_then(|title_array| title_array.as_array())
        .and_then(|arr| arr.first())
        .and_then(|first| first.get("plain_text"))
        .and_then(|text| text.as_str())
        .unwrap_or("Untitled")
        .to_string();

    Some(NotionPage {
        id,
        created_time,
        last_edited_time,
        title,
    })
}

pub fn get_api_key() -> anyhow::Result<String> {
    env::var("NOTION_API_KEY").map_err(|_| {
        anyhow::anyhow!(
            "NOTION_API_KEY environment variable not set. Please set it with: export NOTION_API_KEY=your_api_key"
        )
    })
}
