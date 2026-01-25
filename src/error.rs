//! Error types for the amdm crate.
//!
//! All errors from this crate are represented by [`AmdmError`].
//! The [`Result`] type alias is provided for convenience.

use std::num::ParseIntError;

/// Error type for all amdm operations.
///
/// This enum covers errors from HTTP requests, HTML parsing, and data validation.
///
/// # Example
///
/// ```no_run
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// # tokio_test::block_on(async {
/// use amdm::{AmdmClient, AmdmError, ArtistSlug};
///
/// let client = AmdmClient::new()?;
///
/// match client.artist(ArtistSlug::try_new("nonexistent-artist")?).await {
///     Ok(artist) => println!("Found: {}", artist.name),
///     Err(AmdmError::NotFound) => println!("Artist not found"),
///     Err(e) => println!("Error: {}", e),
/// }
/// # Ok(())
/// # })
/// # }
/// ```
#[derive(Debug, thiserror::Error)]
pub enum AmdmError {
    /// HTTP request failed (network error, timeout, non-2xx response, etc.)
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),

    /// URL parsing failed
    #[error("URL parse error: {0}")]
    Url(#[from] url::ParseError),

    /// Invalid CSS selector (internal error)
    #[error("invalid CSS selector: {0}")]
    Selector(String),

    /// Expected HTML element was not found
    #[error("element not found: {0}")]
    ElementNotFound(&'static str),

    /// Failed to parse a song ID from the page
    #[error("failed to parse song ID: {0}")]
    SongIdParse(#[from] ParseIntError),

    /// Failed to parse a chord notation
    #[error("failed to parse chord: {0}")]
    ChordParse(String),

    /// Failed to parse the result count from search results
    #[error("failed to parse result count")]
    ResultCountParse,

    /// Data validation failed (e.g., empty slug, invalid ID)
    #[error("validation error: {0}")]
    Validation(String),

    /// The requested resource was not found (HTTP 404)
    #[error("page not found (404)")]
    NotFound,

    /// The page structure was unexpected (site may have changed)
    #[error("unexpected page structure: {0}")]
    UnexpectedStructure(String),
}

/// A specialized Result type for amdm operations.
pub type Result<T> = std::result::Result<T, AmdmError>;
