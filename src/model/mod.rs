//! Data model types for songs, artists, search results, and chords.
//!
//! This module contains all the data structures used to represent
//! information fetched from amdm.ru.
//!
//! # Key Types
//!
//! - [`Song`](song::Song) - A complete song with lyrics and chords
//! - [`SearchResult`](search::SearchResult) / [`SearchResults`](search::SearchResults) - Search results
//! - [`ArtistPage`](artist::ArtistPage) - An artist's song listings
//! - [`Chord`](chord::Chord) / [`Note`](chord::Note) - Parsed chord notation
//!
//! See also the [`types`] module for validated ID and slug types.

pub mod artist;
pub mod chord;
pub mod search;
pub mod song;
pub mod types;
