use std::num::ParseIntError;

#[derive(Debug, thiserror::Error)]
pub enum AmdmError {
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),

    #[error("URL parse error: {0}")]
    Url(#[from] url::ParseError),

    #[error("invalid CSS selector: {0}")]
    Selector(String),

    #[error("element not found: {0}")]
    ElementNotFound(&'static str),

    #[error("failed to parse song ID: {0}")]
    SongIdParse(#[from] ParseIntError),

    #[error("failed to parse chord: {0}")]
    ChordParse(String),

    #[error("failed to parse result count")]
    ResultCountParse,

    #[error("validation error: {0}")]
    Validation(String),

    #[error("page not found (404)")]
    NotFound,

    #[error("unexpected page structure: {0}")]
    UnexpectedStructure(String),
}

pub type Result<T> = std::result::Result<T, AmdmError>;
