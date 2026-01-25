use reqwest::{Client, StatusCode};
use url::Url;

use crate::error::{AmdmError, Result};
use crate::model::artist::ArtistPage;
use crate::model::search::{SearchResult, SearchResults};
use crate::model::song::Song;
use crate::model::types::*;
use crate::parse;

const BASE_URL: &str = "https://amdm.ru";

pub struct AmdmClient {
    client: Client,
}

impl AmdmClient {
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

    pub async fn song_from_result(&self, result: &SearchResult) -> Result<Song> {
        self.song(
            result.artist_slug.clone(),
            result.song_id,
            result.song_slug.clone(),
        )
        .await
    }

    pub async fn artist(&self, slug: ArtistSlug) -> Result<ArtistPage> {
        let url = format!("{BASE_URL}/akkordi/{slug}/");
        let html = self.fetch_html(&url).await?;
        parse::artist::parse_artist_page(&html, slug)
    }
}
