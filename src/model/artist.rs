//! Artist page types.
//!
//! This module contains types for representing an artist's page on amdm.ru,
//! including their song listings.

use serde::{Deserialize, Serialize};

use super::types::{ArtistSlug, SongId, SongSlug, ViewCount};

/// A song entry on an artist's page.
///
/// Contains basic information about the song; use [`AmdmClient::song`](crate::AmdmClient::song)
/// to fetch the full song content.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtistSong {
    /// Song title
    pub title: String,
    /// Unique song ID
    pub song_id: SongId,
    /// URL slug for the song
    pub song_slug: SongSlug,
    /// Whether this song has an associated video
    pub has_video: bool,
    /// View count, if available
    pub views: Option<ViewCount>,
}

/// An artist's page with their song listings.
///
/// Returned by [`AmdmClient::artist`](crate::AmdmClient::artist).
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
/// if artist.copyright_removed {
///     println!("Note: Some songs may be unavailable due to copyright");
/// }
///
/// for song in &artist.songs {
///     println!("  - {} ({})", song.title, song.song_id);
/// }
/// # Ok(())
/// # })
/// # }
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtistPage {
    /// Artist/band name
    pub name: String,
    /// URL slug for the artist
    pub slug: ArtistSlug,
    /// List of songs by this artist
    pub songs: Vec<ArtistSong>,
    /// Whether some songs have been removed due to copyright claims
    pub copyright_removed: bool,
}
