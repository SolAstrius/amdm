use crate::error::{AmdmError, Result};
use crate::model::chord::{Chord, ChordAnnotation, ChordQuality, Note};

fn parse_note(s: &str) -> Option<(Note, &str)> {
    if s.is_empty() {
        return None;
    }

    let first = s.as_bytes()[0];
    if !matches!(first, b'A'..=b'G') {
        return None;
    }

    let rest = &s[1..];
    if let Some(after_sharp) = rest.strip_prefix('#') {
        let note_str = &s[..2];
        let note: Note = note_str.parse().ok()?;
        Some((note, after_sharp))
    } else if rest.starts_with('b') && first != b'B' {
        let note_str = &s[..2];
        let note: Note = note_str.parse().ok()?;
        Some((note, &rest[1..]))
    } else if rest.starts_with('b') && first == b'B' {
        // "Bb" → A#/Bb
        let note: Note = "Bb".parse().ok()?;
        Some((note, &rest[1..]))
    } else {
        let note_str = &s[..1];
        let note: Note = note_str.parse().ok()?;
        Some((note, rest))
    }
}

pub fn parse_chord(raw: &str) -> Result<ChordAnnotation> {
    let s = raw.trim();
    if s.is_empty() {
        return Err(AmdmError::ChordParse("empty chord string".into()));
    }

    // Split on '/' for bass note
    let (main_part, bass_str) = match s.find('/') {
        Some(idx) => (&s[..idx], Some(&s[idx + 1..])),
        None => (s, None),
    };

    let (root, quality_str) = parse_note(main_part)
        .ok_or_else(|| AmdmError::ChordParse(format!("invalid root in '{raw}'")))?;

    let quality = ChordQuality::from_suffix(quality_str);

    let bass = match bass_str {
        Some(bs) => {
            let (note, _) = parse_note(bs)
                .ok_or_else(|| AmdmError::ChordParse(format!("invalid bass note in '{raw}'")))?;
            Some(note)
        }
        None => None,
    };

    Ok(ChordAnnotation {
        raw: raw.to_string(),
        parsed: Chord {
            root,
            quality,
            bass,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_major() {
        let c = parse_chord("G").unwrap();
        assert_eq!(c.parsed.root, Note::G);
        assert_eq!(c.parsed.quality, ChordQuality::Major);
        assert_eq!(c.parsed.bass, None);
    }

    #[test]
    fn minor() {
        let c = parse_chord("Em").unwrap();
        assert_eq!(c.parsed.root, Note::E);
        assert_eq!(c.parsed.quality, ChordQuality::Minor);
    }

    #[test]
    fn dom7() {
        let c = parse_chord("B7").unwrap();
        assert_eq!(c.parsed.root, Note::B);
        assert_eq!(c.parsed.quality, ChordQuality::Dom7);
    }

    #[test]
    fn slash_chord() {
        let c = parse_chord("G/B").unwrap();
        assert_eq!(c.parsed.root, Note::G);
        assert_eq!(c.parsed.quality, ChordQuality::Major);
        assert_eq!(c.parsed.bass, Some(Note::B));
    }

    #[test]
    fn sharp_root_minor() {
        let c = parse_chord("C#m").unwrap();
        assert_eq!(c.parsed.root, Note::Csharp);
        assert_eq!(c.parsed.quality, ChordQuality::Minor);
    }

    #[test]
    fn flat_root() {
        let c = parse_chord("Bb").unwrap();
        assert_eq!(c.parsed.root, Note::Asharp);
        assert_eq!(c.parsed.quality, ChordQuality::Major);
    }

    #[test]
    fn add9() {
        let c = parse_chord("Cadd9").unwrap();
        assert_eq!(c.parsed.root, Note::C);
        assert_eq!(c.parsed.quality, ChordQuality::Add9);
    }

    #[test]
    fn slash_with_sharp_bass() {
        let c = parse_chord("Am/G#").unwrap();
        assert_eq!(c.parsed.root, Note::A);
        assert_eq!(c.parsed.quality, ChordQuality::Minor);
        assert_eq!(c.parsed.bass, Some(Note::Gsharp));
    }

    #[test]
    fn min7() {
        let c = parse_chord("Em7").unwrap();
        assert_eq!(c.parsed.root, Note::E);
        assert_eq!(c.parsed.quality, ChordQuality::Min7);
    }

    #[test]
    fn transpose() {
        let c = parse_chord("Am").unwrap();
        let t = c.parsed.transpose(2);
        assert_eq!(t.root, Note::B);
        assert_eq!(t.quality, ChordQuality::Minor);
    }
}
