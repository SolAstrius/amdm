//! Song structure and related types.
//!
//! This module defines the data structures for representing songs with
//! lyrics, chords, and metadata as parsed from amdm.ru.

use serde::{Deserialize, Serialize};
use strum::{Display, EnumString};

use super::chord::ChordAnnotation;
use super::types::{ArtistSlug, SongId, SongSlug, Tonality, ViewCount};

/// The type of a song section (verse, chorus, etc.).
///
/// Section headers on amdm.ru use Russian names which are mapped to these variants.
/// Both Russian and English names are accepted when parsing.
///
/// # Example
///
/// ```
/// use amdm::SectionKind;
/// use std::str::FromStr;
///
/// let verse = SectionKind::from_str("Verse")?;
/// let chorus = SectionKind::from_str("Chorus")?;
///
/// assert_eq!(verse, SectionKind::Verse);
/// assert_eq!(chorus, SectionKind::Chorus);
/// # Ok::<(), strum::ParseError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, EnumString, Display, Serialize, Deserialize)]
pub enum SectionKind {
    /// Introduction section
    #[strum(serialize = "Вступление", serialize = "Intro")]
    Intro,
    /// Verse section
    #[strum(serialize = "Куплет", serialize = "Verse")]
    Verse,
    /// Chorus/refrain section
    #[strum(serialize = "Припев", serialize = "Chorus")]
    Chorus,
    /// Instrumental interlude
    #[strum(serialize = "Проигрыш", serialize = "Interlude")]
    Interlude,
    /// Bridge section
    #[strum(serialize = "Бридж", serialize = "Bridge")]
    Bridge,
    /// Solo section (usually instrumental)
    #[strum(serialize = "Соло", serialize = "Solo")]
    Solo,
    /// Outro/ending section
    #[strum(serialize = "Аутро", serialize = "Outro", serialize = "Концовка")]
    Outro,
    /// Coda section
    #[strum(serialize = "Кода", serialize = "Coda")]
    Coda,
    /// Transition between sections
    #[strum(serialize = "Переход", serialize = "Transition")]
    Transition,
    /// Any other section type not covered above
    #[strum(disabled)]
    Other(String),
}

/// A section header parsed from the song.
///
/// Contains the section type, optional number (e.g., "Verse 2"), and the raw text.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SectionHeader {
    /// The type of section
    pub kind: SectionKind,
    /// Optional section number (1, 2, 3, etc.)
    pub number: Option<u8>,
    /// The original header text
    pub raw: String,
}

/// A chord placed at a specific column position above a lyric line.
///
/// The `column` indicates the character position in the lyrics where
/// this chord should be played.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChordPlacement {
    /// The chord annotation with raw text and parsed structure
    pub chord: ChordAnnotation,
    /// Zero-indexed column position in the lyrics line
    pub column: usize,
}

/// A line of lyrics with chords positioned above it.
///
/// Chords are stored separately from the lyrics text, with each chord
/// having a column position indicating where it aligns with the lyrics.
///
/// # Example
///
/// ```
/// use amdm::SongLine;
///
/// fn example(line: &SongLine) {
///     // Check if this is a chord-only line (no lyrics)
///     if line.is_chord_only() {
///         println!("Instrumental: {:?}", line.chords);
///     } else {
///         println!("Lyrics: {}", line.lyrics);
///     }
/// }
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SongLine {
    /// The lyrics text
    pub lyrics: String,
    /// Chords with their positions above the lyrics
    pub chords: Vec<ChordPlacement>,
}

impl SongLine {
    /// Returns the lyrics text.
    pub fn lyrics_text(&self) -> &str {
        &self.lyrics
    }

    /// Returns `true` if this line has chords but no lyrics text.
    ///
    /// This is common for instrumental sections or chord-only notation.
    pub fn is_chord_only(&self) -> bool {
        !self.chords.is_empty() && self.lyrics.trim().is_empty()
    }

    /// Returns `true` if this line has neither lyrics nor chords.
    pub fn is_empty(&self) -> bool {
        self.chords.is_empty() && self.lyrics.trim().is_empty()
    }

    /// Returns `true` if this line has any chords.
    pub fn has_chords(&self) -> bool {
        !self.chords.is_empty()
    }
}

/// A section of a song containing lines of lyrics and chords.
///
/// Sections may have a header (e.g., "Verse 1", "Chorus") or be unnamed.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SongSection {
    /// Optional section header
    pub header: Option<SectionHeader>,
    /// Lines of lyrics and chords in this section
    pub lines: Vec<SongLine>,
}

/// An author's comment attached to a song.
///
/// Comments often contain performance notes, tuning instructions, or
/// other information from the person who transcribed the chords.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthorComment {
    /// The comment text
    pub text: String,
}

/// Metadata about a song.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SongMeta {
    /// View count on the site
    pub views: Option<ViewCount>,
    /// Tonality adjustment (capo position or transposition)
    pub tonality: Option<Tonality>,
    /// Whether this is marked as a new song
    pub is_new: bool,
}

/// A complete song with lyrics, chords, and metadata.
///
/// This is the primary data structure returned by [`AmdmClient::song`](crate::AmdmClient::song).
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
/// if let Some(result) = results.results.first() {
///     let song = client.song_from_result(result).await?;
///
///     println!("Artist: {}", song.artist);
///     println!("Title: {}", song.title);
///     println!("Unique chords: {:?}", song.unique_chords);
///
///     for section in &song.sections {
///         if let Some(header) = &section.header {
///             println!("\n[{}]", header.raw);
///         }
///         for line in &section.lines {
///             println!("{}", line.lyrics);
///         }
///     }
/// }
/// # Ok(())
/// # })
/// # }
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Song {
    /// Artist/band name
    pub artist: String,
    /// Song title
    pub title: String,
    /// URL slug for the artist
    pub artist_slug: ArtistSlug,
    /// Unique song ID
    pub song_id: SongId,
    /// URL slug for the song
    pub song_slug: SongSlug,
    /// Song sections (verses, choruses, etc.)
    pub sections: Vec<SongSection>,
    /// Optional author comment
    pub comment: Option<AuthorComment>,
    /// List of unique chord names used in the song
    pub unique_chords: Vec<String>,
    /// Song metadata
    pub meta: SongMeta,
}
