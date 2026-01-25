use serde::{Deserialize, Serialize};

use super::types::{ArtistSlug, SongId, SongSlug, ViewCount};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtistSong {
    pub title: String,
    pub song_id: SongId,
    pub song_slug: SongSlug,
    pub has_video: bool,
    pub views: Option<ViewCount>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtistPage {
    pub name: String,
    pub slug: ArtistSlug,
    pub songs: Vec<ArtistSong>,
    pub copyright_removed: bool,
}
