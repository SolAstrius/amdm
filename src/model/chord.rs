use serde::{Deserialize, Serialize};
use strum::{Display, EnumString};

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

    pub fn transpose(self, semitones: i8) -> Self {
        Self::from_semitone(self.semitone() + semitones)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ChordQuality {
    Major,
    Minor,
    Dom7,
    Min7,
    Maj7,
    Dim,
    Aug,
    Sus2,
    Sus4,
    Add9,
    Dom9,
    Major6,
    Minor6,
    Power,
    Dom7Sus4,
    Other(String),
}

impl ChordQuality {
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

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Chord {
    pub root: Note,
    pub quality: ChordQuality,
    pub bass: Option<Note>,
}

impl Chord {
    pub fn transpose(&self, semitones: i8) -> Self {
        Self {
            root: self.root.transpose(semitones),
            quality: self.quality.clone(),
            bass: self.bass.map(|b| b.transpose(semitones)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ChordAnnotation {
    pub raw: String,
    pub parsed: Chord,
}
