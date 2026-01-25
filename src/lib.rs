pub mod client;
pub mod display;
pub mod error;
pub mod model;
pub(crate) mod parse;
pub mod stress;

pub use client::AmdmClient;
pub use error::{AmdmError, Result};
pub use model::artist::{ArtistPage, ArtistSong};
pub use model::chord::{Chord, ChordAnnotation, ChordQuality, Note};
pub use model::search::{Pagination, SearchResult, SearchResults};
pub use model::song::{
    AuthorComment, ChordPlacement, SectionHeader, SectionKind, Song, SongLine, SongMeta,
    SongSection,
};
pub use model::types::{ArtistSlug, SongId, SongSlug, Tonality, ViewCount};
