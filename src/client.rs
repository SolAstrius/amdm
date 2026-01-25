//! HTTP client for interacting with amdm.ru.

use reqwest::{Client, StatusCode};
use url::Url;

use crate::error::{AmdmError, Result};
use crate::model::artist::ArtistPage;
use crate::model::search::{SearchResult, SearchResults};
use crate::model::song::Song;
use crate::model::types::*;
use crate::parse;

const BASE_URL: &str = "https://amdm.ru";

/// HTTP client for fetching songs, artists, and search results from amdm.ru.
///
/// The client handles cookie management and sets appropriate headers to mimic
/// a browser request. All methods are async and require a tokio runtime.
///
/// # Example
///
/// ```no_run
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// # tokio_test::block_on(async {
/// use amdm::AmdmClient;
///
/// let client = AmdmClient::new()?;
///
/// // Search for songs
/// let results = client.search("металлика", 1).await?;
///
/// // Fetch a specific song
/// if let Some(result) = results.results.first() {
///     let song = client.song_from_result(result).await?;
///     println!("{} - {}", song.artist, song.title);
/// }
/// # Ok(())
/// # })
/// # }
/// ```
pub struct AmdmClient {
    client: Client,
}

impl std::fmt::Debug for AmdmClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AmdmClient").finish_non_exhaustive()
    }
}

impl AmdmClient {
    /// Creates a new client with default settings.
    ///
    /// The client is configured with:
    /// - Cookie storage enabled for session management
    /// - Firefox user agent for compatibility
    /// - Russian language preference headers
    ///
    /// # Errors
    ///
    /// Returns an error if the underlying HTTP client fails to build
    /// (e.g., TLS initialization failure).
    ///
    /// # Example
    ///
    /// ```no_run
    /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// use amdm::AmdmClient;
    ///
    /// let client = AmdmClient::new()?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn new() -> Result<Self> {
        let client = Client::builder()
            .cookie_store(true)
            .user_agent("Mozilla/5.0 (X11; Linux x86_64; rv:128.0) Gecko/20100101 Firefox/128.0")
            .default_headers({
                let mut h = reqwest::header::HeaderMap::new();
                h.insert(
                    reqwest::header::ACCEPT_LANGUAGE,
                    "ru-RU,ru;q=0.9,en-US;q=0.5".parse().unwrap(),
                );
                h.insert(
                    reqwest::header::REFERER,
                    BASE_URL.parse().unwrap(),
                );
                h
            })
            .build()?;
        Ok(Self { client })
    }

    async fn fetch_html(&self, url: &str) -> Result<String> {
        let resp = self.client.get(url).send().await?;
        if resp.status() == StatusCode::NOT_FOUND {
            return Err(AmdmError::NotFound);
        }
        let text = resp.error_for_status()?.text().await?;
        Ok(text)
    }

    /// Searches for songs matching the given query.
    ///
    /// Results are paginated; use `page` to fetch additional pages (1-indexed).
    /// The returned [`SearchResults`] contains pagination info to determine
    /// if more pages are available.
    ///
    /// # Arguments
    ///
    /// * `query` - Search terms (song title, artist name, or lyrics)
    /// * `page` - Page number (1 for first page)
    ///
    /// # Errors
    ///
    /// - [`AmdmError::Http`] - Network or HTTP errors
    /// - [`AmdmError::Url`] - Invalid URL construction (shouldn't happen with valid input)
    /// - [`AmdmError::ElementNotFound`] - Page structure changed unexpectedly
    ///
    /// # Example
    ///
    /// ```no_run
    /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// # tokio_test::block_on(async {
    /// use amdm::AmdmClient;
    ///
    /// let client = AmdmClient::new()?;
    /// let results = client.search("кино", 1).await?;
    ///
    /// for result in &results.results {
    ///     println!("{} - {}", result.artist_name, result.song_title);
    /// }
    ///
    /// if results.pagination.has_next {
    ///     let page2 = client.search("кино", 2).await?;
    /// }
    /// # Ok(())
    /// # })
    /// # }
    /// ```
    pub async fn search(&self, query: &str, page: u32) -> Result<SearchResults> {
        let url = if page <= 1 {
            let mut u = Url::parse(&format!("{BASE_URL}/search/"))?;
            u.query_pairs_mut().append_pair("q", query);
            u.to_string()
        } else {
            let mut u = Url::parse(&format!("{BASE_URL}/search/page{page}/"))?;
            u.query_pairs_mut().append_pair("q", query);
            u.to_string()
        };

        let html = self.fetch_html(&url).await?;
        parse::search::parse_search_page(&html, query)
    }

    /// Fetches a song by its URL components.
    ///
    /// The URL structure is `https://amdm.ru/akkordi/{artist_slug}/{song_id}/{song_slug}/`.
    /// These components are typically obtained from a [`SearchResult`].
    ///
    /// For convenience, use [`song_from_result`](Self::song_from_result) when you have
    /// a search result.
    ///
    /// # Errors
    ///
    /// - [`AmdmError::NotFound`] - Song does not exist (404)
    /// - [`AmdmError::Http`] - Network or HTTP errors
    /// - [`AmdmError::ElementNotFound`] - Page structure changed unexpectedly
    ///
    /// # Example
    ///
    /// ```no_run
    /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// # tokio_test::block_on(async {
    /// use amdm::{AmdmClient, ArtistSlug, SongId, SongSlug};
    ///
    /// let client = AmdmClient::new()?;
    ///
    /// let song = client.song(
    ///     ArtistSlug::try_new("kino")?,
    ///     SongId::try_new(12345)?,
    ///     SongSlug::try_new("gruppa-krovi")?,
    /// ).await?;
    ///
    /// println!("{}", song.title);
    /// # Ok(())
    /// # })
    /// # }
    /// ```
    pub async fn song(
        &self,
        artist_slug: ArtistSlug,
        song_id: SongId,
        song_slug: SongSlug,
    ) -> Result<Song> {
        let url = format!(
            "{BASE_URL}/akkordi/{artist_slug}/{song_id}/{song_slug}/"
        );
        let html = self.fetch_html(&url).await?;
        parse::song::parse_song_page(&html, artist_slug, song_id, song_slug)
    }

    /// Fetches a song from a search result.
    ///
    /// This is a convenience wrapper around [`song`](Self::song) that extracts
    /// the URL components from a [`SearchResult`].
    ///
    /// # Errors
    ///
    /// - [`AmdmError::NotFound`] - Song no longer exists
    /// - [`AmdmError::Http`] - Network or HTTP errors
    ///
    /// # Example
    ///
    /// ```no_run
    /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// # tokio_test::block_on(async {
    /// use amdm::AmdmClient;
    ///
    /// let client = AmdmClient::new()?;
    /// let results = client.search("ддт", 1).await?;
    ///
    /// if let Some(result) = results.results.first() {
    ///     let song = client.song_from_result(result).await?;
    ///     println!("Chords: {:?}", song.unique_chords);
    /// }
    /// # Ok(())
    /// # })
    /// # }
    /// ```
    pub async fn song_from_result(&self, result: &SearchResult) -> Result<Song> {
        self.song(
            result.artist_slug.clone(),
            result.song_id,
            result.song_slug.clone(),
        )
        .await
    }

    /// Fetches an artist's page with their song listings.
    ///
    /// Returns the artist's name and a list of all their songs available on the site.
    /// Note that some artists may have songs removed due to copyright claims.
    ///
    /// # Errors
    ///
    /// - [`AmdmError::NotFound`] - Artist does not exist (404)
    /// - [`AmdmError::Http`] - Network or HTTP errors
    ///
    /// # Example
    ///
    /// ```no_run
    /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// # tokio_test::block_on(async {
    /// use amdm::{AmdmClient, ArtistSlug};
    ///
    /// let client = AmdmClient::new()?;
    /// let artist = client.artist(ArtistSlug::try_new("kino")?).await?;
    ///
    /// println!("{} has {} songs", artist.name, artist.songs.len());
    ///
    /// for song in &artist.songs {
    ///     println!("  - {}", song.title);
    /// }
    /// # Ok(())
    /// # })
    /// # }
    /// ```
    pub async fn artist(&self, slug: ArtistSlug) -> Result<ArtistPage> {
        let url = format!("{BASE_URL}/akkordi/{slug}/");
        let html = self.fetch_html(&url).await?;
        parse::artist::parse_artist_page(&html, slug)
    }
}
