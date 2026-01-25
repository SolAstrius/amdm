//! Search results and pagination types.
//!
//! This module contains types for representing search results from amdm.ru,
//! including pagination information.

use serde::{Deserialize, Serialize};

use super::types::{ArtistSlug, SongId, SongSlug};

/// A single search result for a song.
///
/// Contains enough information to display the result and fetch the full song.
///
/// # Example
///
/// ```no_run
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// # tokio_test::block_on(async {
/// use amdm::AmdmClient;
///
/// let client = AmdmClient::new()?;
/// let results = client.search("test", 1).await?;
///
/// for result in &results.results {
///     println!("{} - {}", result.artist_name, result.song_title);
///     println!("  URL: {}", result.song_url());
/// }
/// # Ok(())
/// # })
/// # }
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    /// Position in the search results (1-indexed)
    pub index: u32,
    /// Display name of the artist
    pub artist_name: String,
    /// URL slug for the artist
    pub artist_slug: ArtistSlug,
    /// Optional thumbnail image URL for the artist
    pub artist_thumbnail: Option<String>,
    /// Display title of the song
    pub song_title: String,
    /// Unique song ID
    pub song_id: SongId,
    /// URL slug for the song
    pub song_slug: SongSlug,
}

impl SearchResult {
    /// Returns the full URL to the song page.
    ///
    /// # Example
    ///
    /// ```
    /// # fn example(result: &amdm::SearchResult) {
    /// let url = result.song_url();
    /// println!("View song at: {}", url);
    /// # }
    /// ```
    pub fn song_url(&self) -> String {
        format!(
            "https://amdm.ru/akkordi/{}/{}/{}/",
            self.artist_slug, self.song_id, self.song_slug
        )
    }

    /// Returns the full URL to the artist's page.
    ///
    /// # Example
    ///
    /// ```
    /// # fn example(result: &amdm::SearchResult) {
    /// let url = result.artist_url();
    /// println!("View all songs by {} at: {}", result.artist_name, url);
    /// # }
    /// ```
    pub fn artist_url(&self) -> String {
        format!("https://amdm.ru/akkordi/{}/", self.artist_slug)
    }
}

/// Pagination information for search results.
///
/// Use this to implement pagination in your application.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Pagination {
    /// The current page number (1-indexed)
    pub current_page: u32,
    /// List of available page numbers
    pub available_pages: Vec<u32>,
    /// Whether there are more results after this page
    pub has_next: bool,
    /// Whether there are results before this page
    pub has_prev: bool,
    /// Total number of results, if available
    pub total_results: Option<u64>,
}

/// Collection of search results with pagination.
///
/// Returned by [`AmdmClient::search`](crate::AmdmClient::search).
///
/// # Example
///
/// ```no_run
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// # tokio_test::block_on(async {
/// use amdm::AmdmClient;
///
/// let client = AmdmClient::new()?;
/// let mut page = 1;
///
/// loop {
///     let results = client.search("rock", page).await?;
///
///     println!("Page {} results:", results.pagination.current_page);
///     for result in &results.results {
///         println!("  {} - {}", result.artist_name, result.song_title);
///     }
///
///     if !results.pagination.has_next {
///         break;
///     }
///     page += 1;
/// }
/// # Ok(())
/// # })
/// # }
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResults {
    /// The search query that produced these results
    pub query: String,
    /// List of matching songs
    pub results: Vec<SearchResult>,
    /// Pagination information
    pub pagination: Pagination,
}
