use thiserror::Error;

#[derive(Debug, Error)]
pub enum NotionError {
    #[error("Notion API error ({status_text}): {message} {hint}")]
    Api {
        status: u16,
        status_text: String,
        message: String,
        hint: &'static str,
    },

    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),

    #[error(transparent)]
    Header(#[from] reqwest::header::InvalidHeaderValue),

    #[error("{0}")]
    Parse(String),

    #[error("{0}")]
    InvalidInput(String),
}

impl NotionError {
    pub fn status(&self) -> Option<u16> {
        if let NotionError::Api { status, .. } = self {
            Some(*status)
        } else {
            None
        }
    }

    pub fn is_rate_limited(&self) -> bool {
        self.status() == Some(429)
    }
}

pub type Result<T> = std::result::Result<T, NotionError>;
