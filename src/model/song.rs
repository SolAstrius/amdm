use serde::{Deserialize, Serialize};
use strum::{Display, EnumString};

use super::chord::ChordAnnotation;
use super::types::{ArtistSlug, SongId, SongSlug, Tonality, ViewCount};

#[derive(Debug, Clone, PartialEq, Eq, Hash, EnumString, Display, Serialize, Deserialize)]
pub enum SectionKind {
    #[strum(serialize = "Вступление", serialize = "Intro")]
    Intro,
    #[strum(serialize = "Куплет", serialize = "Verse")]
    Verse,
    #[strum(serialize = "Припев", serialize = "Chorus")]
    Chorus,
    #[strum(serialize = "Проигрыш", serialize = "Interlude")]
    Interlude,
    #[strum(serialize = "Бридж", serialize = "Bridge")]
    Bridge,
    #[strum(serialize = "Соло", serialize = "Solo")]
    Solo,
    #[strum(serialize = "Аутро", serialize = "Outro", serialize = "Концовка")]
    Outro,
    #[strum(serialize = "Кода", serialize = "Coda")]
    Coda,
    #[strum(serialize = "Переход", serialize = "Transition")]
    Transition,
    #[strum(disabled)]
    Other(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SectionHeader {
    pub kind: SectionKind,
    pub number: Option<u8>,
    pub raw: String,
}

/// A chord placed at a specific column position above a lyric line.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChordPlacement {
    pub chord: ChordAnnotation,
    pub column: usize,
}

/// A line of lyrics with chords positioned above it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SongLine {
    pub lyrics: String,
    pub chords: Vec<ChordPlacement>,
}

impl SongLine {
    pub fn lyrics_text(&self) -> &str {
        &self.lyrics
    }

    pub fn is_chord_only(&self) -> bool {
        !self.chords.is_empty() && self.lyrics.trim().is_empty()
    }

    pub fn is_empty(&self) -> bool {
        self.chords.is_empty() && self.lyrics.trim().is_empty()
    }

    pub fn has_chords(&self) -> bool {
        !self.chords.is_empty()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SongSection {
    pub header: Option<SectionHeader>,
    pub lines: Vec<SongLine>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthorComment {
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SongMeta {
    pub views: Option<ViewCount>,
    pub tonality: Option<Tonality>,
    pub is_new: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Song {
    pub artist: String,
    pub title: String,
    pub artist_slug: ArtistSlug,
    pub song_id: SongId,
    pub song_slug: SongSlug,
    pub sections: Vec<SongSection>,
    pub comment: Option<AuthorComment>,
    pub unique_chords: Vec<String>,
    pub meta: SongMeta,
}
