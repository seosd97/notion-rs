use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotionPage {
    pub id: String,
    #[serde(rename = "created_time")]
    pub created_time: String,
    #[serde(rename = "last_edited_time")]
    pub last_edited_time: String,
    pub title: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub parent_kind: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotionBlock {
    pub id: String,
    pub block_type: String,
    pub text: String,
    pub has_children: bool,
    #[serde(default)]
    pub checked: bool,
    #[serde(default)]
    pub children: Vec<NotionBlock>,
}
