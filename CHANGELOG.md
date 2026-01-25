# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2025-01-25

### Added

- **HTTP Client** (`AmdmClient`)
  - Search for songs on amdm.ru with pagination support
  - Fetch individual songs with lyrics and chord placements
  - Fetch artist pages with song listings
  - Cookie-based session management and browser-like headers

- **Song Model**
  - Structured representation of songs with sections (verse, chorus, etc.)
  - Chord placements with column positions aligned to lyrics
  - Support for section headers, author comments, and metadata
  - View counts and tonality information

- **Chord Parsing**
  - Parse chord notation (Am, G7, Dsus4, C/E, etc.)
  - Support for major, minor, 7th, suspended, augmented, diminished chords
  - Chord transposition by semitones
  - Both sharp and flat notation (C#/Db)
  - German/Russian B/H notation support

- **Russian Stress Marking** (`StressEngine`)
  - Neural network-based stress placement using RUAccent models
  - Automatic model downloading from HuggingFace
  - Homograph resolution for words with multiple stress patterns
  - Yo letter restoration (e -> yo where appropriate)
  - Preserves capitalization and punctuation

- **Meter Analysis** (`stress::meter`)
  - Syllabification of Russian text
  - Stress pattern extraction
  - Classical foot detection (iamb, trochee, dactyl, amphibrach, anapest, etc.)
  - Song-level rhythm analysis with dominant meter detection

### Technical

- ONNX Runtime integration for neural network inference
- Async/await API using tokio
- Comprehensive error types with thiserror
- Validated newtypes for IDs and slugs using nutype
- Serde serialization support for all model types

[0.1.0]: https://github.com/SolAstrius/amdm/releases/tag/v0.1.0
