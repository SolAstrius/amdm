//! Chord representation and music theory primitives.
//!
//! This module provides types for representing musical notes and chords,
//! with support for parsing chord notation commonly used in guitar tablature.

use serde::{Deserialize, Serialize};
use strum::{Display, EnumString};

/// A musical note in the chromatic scale.
///
/// Notes are represented using sharp notation internally, but can be parsed
/// from either sharp or flat notation. The note `B` can also be written as `H`
/// (common in German/Russian notation).
///
/// # Example
///
/// ```
/// use amdm::Note;
/// use std::str::FromStr;
///
/// let c = Note::from_str("C")?;
/// let c_sharp = Note::from_str("C#")?;
/// let d_flat = Note::from_str("Db")?; // Same as C#
///
/// assert_eq!(c_sharp, d_flat);
/// assert_eq!(c.transpose(2), Note::D);
/// # Ok::<(), strum::ParseError>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EnumString, Display, Serialize, Deserialize)]
pub enum Note {
    #[strum(serialize = "C")]
    C,
    #[strum(serialize = "C#", serialize = "Db")]
    Csharp,
    #[strum(serialize = "D")]
    D,
    #[strum(serialize = "D#", serialize = "Eb")]
    Dsharp,
    #[strum(serialize = "E")]
    E,
    #[strum(serialize = "F")]
    F,
    #[strum(serialize = "F#", serialize = "Gb")]
    Fsharp,
    #[strum(serialize = "G")]
    G,
    #[strum(serialize = "G#", serialize = "Ab")]
    Gsharp,
    #[strum(serialize = "A")]
    A,
    #[strum(serialize = "A#", serialize = "Bb")]
    Asharp,
    #[strum(serialize = "B", serialize = "H")]
    B,
}

impl Note {
    /// Returns the semitone value (0-11) of this note, where C = 0.
    ///
    /// # Example
    ///
    /// ```
    /// use amdm::Note;
    ///
    /// assert_eq!(Note::C.semitone(), 0);
    /// assert_eq!(Note::E.semitone(), 4);
    /// assert_eq!(Note::B.semitone(), 11);
    /// ```
    pub fn semitone(self) -> i8 {
        match self {
            Self::C => 0,
            Self::Csharp => 1,
            Self::D => 2,
            Self::Dsharp => 3,
            Self::E => 4,
            Self::F => 5,
            Self::Fsharp => 6,
            Self::G => 7,
            Self::Gsharp => 8,
            Self::A => 9,
            Self::Asharp => 10,
            Self::B => 11,
        }
    }

    /// Creates a note from a semitone value.
    ///
    /// The value wraps around using modular arithmetic, so values outside
    /// 0-11 are valid (e.g., 12 = C, -1 = B).
    ///
    /// # Example
    ///
    /// ```
    /// use amdm::Note;
    ///
    /// assert_eq!(Note::from_semitone(0), Note::C);
    /// assert_eq!(Note::from_semitone(12), Note::C); // Wraps around
    /// assert_eq!(Note::from_semitone(-1), Note::B); // Negative wraps
    /// ```
    pub fn from_semitone(s: i8) -> Self {
        match s.rem_euclid(12) {
            0 => Self::C,
            1 => Self::Csharp,
            2 => Self::D,
            3 => Self::Dsharp,
            4 => Self::E,
            5 => Self::F,
            6 => Self::Fsharp,
            7 => Self::G,
            8 => Self::Gsharp,
            9 => Self::A,
            10 => Self::Asharp,
            11 => Self::B,
            _ => unreachable!(),
        }
    }

    /// Transposes the note by the given number of semitones.
    ///
    /// Positive values transpose up, negative values transpose down.
    ///
    /// # Example
    ///
    /// ```
    /// use amdm::Note;
    ///
    /// assert_eq!(Note::C.transpose(2), Note::D);
    /// assert_eq!(Note::C.transpose(-1), Note::B);
    /// assert_eq!(Note::G.transpose(5), Note::C);
    /// ```
    pub fn transpose(self, semitones: i8) -> Self {
        Self::from_semitone(self.semitone() + semitones)
    }
}

/// The quality (type) of a chord.
///
/// Represents common chord qualities found in popular music notation.
/// Uncommon or complex qualities are stored in the [`Other`](ChordQuality::Other) variant.
///
/// # Example
///
/// ```
/// use amdm::ChordQuality;
///
/// let major = ChordQuality::from_suffix("");
/// let minor = ChordQuality::from_suffix("m");
/// let dom7 = ChordQuality::from_suffix("7");
///
/// assert_eq!(major, ChordQuality::Major);
/// assert_eq!(minor, ChordQuality::Minor);
/// assert_eq!(dom7, ChordQuality::Dom7);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ChordQuality {
    /// Major chord (e.g., C, G, D)
    Major,
    /// Minor chord (e.g., Am, Em, Dm)
    Minor,
    /// Dominant 7th (e.g., G7, D7)
    Dom7,
    /// Minor 7th (e.g., Am7, Em7)
    Min7,
    /// Major 7th (e.g., Cmaj7, Fmaj7)
    Maj7,
    /// Diminished (e.g., Bdim, Bo)
    Dim,
    /// Augmented (e.g., Caug, C+)
    Aug,
    /// Suspended 2nd (e.g., Dsus2)
    Sus2,
    /// Suspended 4th (e.g., Asus4, Asus)
    Sus4,
    /// Added 9th (e.g., Cadd9)
    Add9,
    /// Dominant 9th (e.g., G9)
    Dom9,
    /// Major 6th (e.g., C6)
    Major6,
    /// Minor 6th (e.g., Am6)
    Minor6,
    /// Power chord (e.g., E5, A5)
    Power,
    /// Dominant 7th suspended 4th (e.g., G7sus4)
    Dom7Sus4,
    /// Any other chord quality not covered above
    Other(String),
}

impl ChordQuality {
    /// Parses a chord quality from a suffix string.
    ///
    /// The suffix is the part of a chord symbol after the root note.
    /// An empty string represents a major chord.
    ///
    /// # Example
    ///
    /// ```
    /// use amdm::ChordQuality;
    ///
    /// assert_eq!(ChordQuality::from_suffix(""), ChordQuality::Major);
    /// assert_eq!(ChordQuality::from_suffix("m"), ChordQuality::Minor);
    /// assert_eq!(ChordQuality::from_suffix("min"), ChordQuality::Minor);
    /// assert_eq!(ChordQuality::from_suffix("7"), ChordQuality::Dom7);
    /// assert_eq!(ChordQuality::from_suffix("m7"), ChordQuality::Min7);
    /// assert_eq!(ChordQuality::from_suffix("maj7"), ChordQuality::Maj7);
    /// assert_eq!(ChordQuality::from_suffix("dim"), ChordQuality::Dim);
    /// assert_eq!(ChordQuality::from_suffix("+"), ChordQuality::Aug);
    /// assert_eq!(ChordQuality::from_suffix("sus4"), ChordQuality::Sus4);
    /// ```
    pub fn from_suffix(s: &str) -> Self {
        match s {
            "" => Self::Major,
            "m" | "min" => Self::Minor,
            "7" => Self::Dom7,
            "m7" | "min7" => Self::Min7,
            "maj7" | "M7" => Self::Maj7,
            "dim" | "o" => Self::Dim,
            "aug" | "+" => Self::Aug,
            "sus2" => Self::Sus2,
            "sus4" | "sus" => Self::Sus4,
            "add9" => Self::Add9,
            "9" => Self::Dom9,
            "6" => Self::Major6,
            "m6" | "min6" => Self::Minor6,
            "5" => Self::Power,
            "7sus4" => Self::Dom7Sus4,
            other => Self::Other(other.to_string()),
        }
    }
}

/// A parsed chord with root, quality, and optional bass note.
///
/// Represents a complete chord symbol like "Am", "G7", or "D/F#".
///
/// # Example
///
/// ```
/// use amdm::{Chord, Note, ChordQuality};
///
/// let am = Chord {
///     root: Note::A,
///     quality: ChordQuality::Minor,
///     bass: None,
/// };
///
/// // Transpose up a whole step
/// let bm = am.transpose(2);
/// assert_eq!(bm.root, Note::B);
///
/// // Chord with slash bass
/// let d_over_fsharp = Chord {
///     root: Note::D,
///     quality: ChordQuality::Major,
///     bass: Some(Note::Fsharp),
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Chord {
    /// The root note of the chord
    pub root: Note,
    /// The quality/type of the chord
    pub quality: ChordQuality,
    /// Optional bass note for slash chords (e.g., D/F# has bass = F#)
    pub bass: Option<Note>,
}

impl Chord {
    /// Transposes the chord by the given number of semitones.
    ///
    /// Both the root and bass note (if present) are transposed.
    ///
    /// # Example
    ///
    /// ```
    /// use amdm::{Chord, Note, ChordQuality};
    ///
    /// let g = Chord {
    ///     root: Note::G,
    ///     quality: ChordQuality::Major,
    ///     bass: None,
    /// };
    ///
    /// let a = g.transpose(2);
    /// assert_eq!(a.root, Note::A);
    ///
    /// // Transpose down
    /// let f = g.transpose(-2);
    /// assert_eq!(f.root, Note::F);
    /// ```
    pub fn transpose(&self, semitones: i8) -> Self {
        Self {
            root: self.root.transpose(semitones),
            quality: self.quality.clone(),
            bass: self.bass.map(|b| b.transpose(semitones)),
        }
    }
}

/// A chord annotation combining the raw text with its parsed representation.
///
/// This preserves the original notation (e.g., "Am7" vs "Amin7") while
/// providing access to the parsed [`Chord`] structure.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ChordAnnotation {
    /// The original chord text as it appeared in the source
    pub raw: String,
    /// The parsed chord structure
    pub parsed: Chord,
}
