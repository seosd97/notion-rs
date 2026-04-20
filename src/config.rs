use std::env;

pub const API_BASE_URL: &str = "https://api.notion.com/v1";
pub const NOTION_VERSION: &str = "2026-03-11";

pub struct AppConfig {
    pub notion_api_key: String,
}

impl AppConfig {
    pub fn from_env() -> anyhow::Result<Self> {
        Ok(Self {
            notion_api_key: get_api_key()?,
        })
    }
}

pub fn get_api_key() -> anyhow::Result<String> {
    env::var("NOTION_API_KEY").map_err(|_| {
        anyhow::anyhow!(
            "NOTION_API_KEY environment variable not set. Please set it with: export NOTION_API_KEY=your_api_key"
        )
    })
}
