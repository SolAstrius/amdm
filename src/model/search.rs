use serde::{Deserialize, Serialize};

use super::types::{ArtistSlug, SongId, SongSlug};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub index: u32,
    pub artist_name: String,
    pub artist_slug: ArtistSlug,
    pub artist_thumbnail: Option<String>,
    pub song_title: String,
    pub song_id: SongId,
    pub song_slug: SongSlug,
}

impl SearchResult {
    pub fn song_url(&self) -> String {
        format!(
            "https://amdm.ru/akkordi/{}/{}/{}/",
            self.artist_slug, self.song_id, self.song_slug
        )
    }

    pub fn artist_url(&self) -> String {
        format!("https://amdm.ru/akkordi/{}/", self.artist_slug)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pagination {
    pub current_page: u32,
    pub available_pages: Vec<u32>,
    pub has_next: bool,
    pub has_prev: bool,
    pub total_results: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResults {
    pub query: String,
    pub results: Vec<SearchResult>,
    pub pagination: Pagination,
}
