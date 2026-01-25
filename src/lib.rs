//! Rust client for [amdm.ru](https://amdm.ru) with Russian lyrics stress marking and meter analysis.
//!
//! This crate provides:
//!
//! - **Web scraping client** for amdm.ru, a popular Russian guitar chord/lyrics database
//! - **Chord parsing** with support for various chord notations (Am, C#m7, Dsus4, etc.)
//! - **Russian stress marking** using neural network models (RUAccent) to add stress marks to lyrics
//!   *(requires `stress` feature, enabled by default)*
//! - **Meter analysis** to detect poetic feet (iamb, trochee, dactyl, etc.) in stressed text
//!   *(requires `stress` feature)*
//!
//! # Feature Flags
//!
//! - **`stress`** *(enabled by default)* — Enables the [`stress`] module with neural network-based
//!   Russian stress marking and meter analysis. Disable with `default-features = false` to reduce
//!   dependencies if you only need the HTTP client.
//!
//! # Quick Start
//!
//! Search for songs and fetch lyrics with chords:
//!
//! ```no_run
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # tokio_test::block_on(async {
//! use amdm::AmdmClient;
//!
//! let client = AmdmClient::new()?;
//!
//! // Search for a song
//! let results = client.search("кино группа крови", 1).await?;
//! println!("Found {} results", results.results.len());
//!
//! // Fetch the first result
//! if let Some(result) = results.results.first() {
//!     let song = client.song_from_result(result).await?;
//!     println!("{} - {}", song.artist, song.title);
//!
//!     // Print lyrics with chord positions
//!     for section in &song.sections {
//!         for line in &section.lines {
//!             if !line.chords.is_empty() {
//!                 println!("Chords: {:?}", line.chords.iter().map(|c| &c.chord.raw).collect::<Vec<_>>());
//!             }
//!             println!("{}", line.lyrics);
//!         }
//!     }
//! }
//! # Ok(())
//! # })
//! # }
//! ```
//!
//! # Stress Marking
//!
//! *(Requires `stress` feature, enabled by default)*
//!
//! Add stress marks to Russian text using the [`stress`] module. The stress engine uses
//! neural network models from the [RUAccent](https://github.com/ruaccent) project.
//!
#![cfg_attr(feature = "stress", doc = "```no_run")]
#![cfg_attr(not(feature = "stress"), doc = "```ignore")]
//! # fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
//! use amdm::stress::{StressEngine, download};
//! use std::path::Path;
//!
//! // Models are downloaded automatically on first use
//! let model_dir = download::cache_dir();
//!
//! // Load the stress engine (requires model files)
//! let mut engine = StressEngine::load(&model_dir)?;
//!
//! // Process text - adds '+' before stressed vowels
//! let stressed = engine.process("Теплое место, но улицы ждут");
//! println!("{}", stressed); // "Т+ёплое м+есто, но +улицы жд+ут"
//! # Ok(())
//! # }
//! ```
//!
//! # Meter Analysis
//!
//! *(Requires `stress` feature)*
//!
//! Analyze the rhythmic structure of stressed text:
//!
#![cfg_attr(feature = "stress", doc = "```")]
#![cfg_attr(not(feature = "stress"), doc = "```ignore")]
//! use amdm::stress::meter::{analyze_line, analyze_song};
//!
//! // Analyze a single line
//! let rhythm = analyze_line("Т+ёплое м+есто, но +улицы жд+ут");
//! println!("{}", rhythm); // Shows stress pattern and detected feet
//!
//! // Analyze multiple lines to detect dominant meter
//! let lines = vec!["Т+ёплое м+есто", "но +улицы жд+ут"];
//! let song_rhythm = analyze_song(&lines.iter().map(|s| *s).collect::<Vec<_>>());
//! println!("{}", song_rhythm);
//! ```
//!
//! # Key Types
//!
//! - [`AmdmClient`] - HTTP client for amdm.ru with search, song, and artist fetching
//! - [`Song`] - A song with metadata, sections, lyrics, and chord placements
//! - [`SearchResult`] / [`SearchResults`] - Search results with pagination
//! - [`ArtistPage`] - An artist's page with their song listings
//! - [`Chord`], [`Note`], [`ChordQuality`] - Parsed chord representations
//!
//! With the `stress` feature enabled:
//! - [`stress::StressEngine`] - Neural network-based Russian stress marker
//! - [`stress::meter::Foot`], [`stress::meter::Beat`] - Poetic meter analysis types

pub mod client;
pub mod display;
pub mod error;
pub mod model;
pub(crate) mod parse;

#[cfg(feature = "stress")]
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
pub use model::types::{
    ArtistSlug, ArtistSlugError, SongId, SongIdError, SongSlug, SongSlugError, Tonality,
    TonalityError, ViewCount,
};
