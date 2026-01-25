use std::fmt;

use crate::model::artist::ArtistPage;
use crate::model::search::SearchResults;
use crate::model::song::{Song, SongLine, SongSection};

#[cfg(feature = "stress")]
use crate::stress::meter::{LineRhythm, SongRhythm};

/// Display wrapper for search results.
#[derive(Debug)]
pub struct SearchDisplay<'a>(pub &'a SearchResults);

impl fmt::Display for SearchDisplay<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let r = self.0;
        if r.results.is_empty() {
            return writeln!(f, "No results for «{}»", r.query);
        }

        if let Some(total) = r.pagination.total_results {
            writeln!(f, "Results for «{}» ({total} total):\n", r.query)?;
        } else {
            writeln!(f, "Results for «{}»:\n", r.query)?;
        }

        for res in &r.results {
            writeln!(
                f,
                "  {index}. {artist} — {title}",
                index = res.index,
                artist = res.artist_name,
                title = res.song_title,
            )?;
        }

        let p = &r.pagination;
        if p.has_next || p.has_prev {
            writeln!(f)?;
            write!(f, "Page {}", p.current_page)?;
            if !p.available_pages.is_empty() {
                let last = p.available_pages.iter().max().unwrap_or(&p.current_page);
                write!(f, " of {last}")?;
            }
            writeln!(f)?;
        }

        Ok(())
    }
}

/// Display wrapper for a full song with chords.
#[derive(Debug)]
pub struct SongDisplay<'a>(pub &'a Song);

impl fmt::Display for SongDisplay<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let song = self.0;

        // Header
        writeln!(f, "{} — {}", song.artist, song.title)?;
        if !song.unique_chords.is_empty() {
            writeln!(f, "Chords: {}", song.unique_chords.join(", "))?;
        }
        writeln!(f)?;

        for section in &song.sections {
            fmt_section(f, section)?;
        }

        if let Some(comment) = &song.comment {
            writeln!(f, "---")?;
            writeln!(f, "{}", comment.text)?;
        }

        Ok(())
    }
}

fn fmt_section(f: &mut fmt::Formatter<'_>, section: &SongSection) -> fmt::Result {
    if let Some(header) = &section.header {
        writeln!(f, "{}", header.raw)?;
    }

    for line in &section.lines {
        fmt_line(f, line)?;
    }

    writeln!(f)
}

fn fmt_line(f: &mut fmt::Formatter<'_>, line: &SongLine) -> fmt::Result {
    if line.is_empty() {
        return writeln!(f);
    }

    // Build chord line: place each chord's raw text at its column position.
    if !line.chords.is_empty() {
        let mut chord_buf = String::new();
        for placement in &line.chords {
            let col = placement.column;
            if chord_buf.len() < col {
                for _ in 0..(col - chord_buf.len()) {
                    chord_buf.push(' ');
                }
            }
            chord_buf.push_str(&placement.chord.raw);
        }
        writeln!(f, "{}", chord_buf)?;
    }

    // Only print lyric line if it has content
    let trimmed = line.lyrics.trim_end();
    if !trimmed.is_empty() {
        writeln!(f, "{trimmed}")?;
    }

    Ok(())
}

/// Display wrapper for an artist page.
#[derive(Debug)]
pub struct ArtistDisplay<'a>(pub &'a ArtistPage);

impl fmt::Display for ArtistDisplay<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let page = self.0;
        writeln!(f, "{}", page.name)?;
        writeln!(f)?;

        if page.copyright_removed {
            writeln!(f, "(some songs removed by copyright holder)\n")?;
        }

        for (i, song) in page.songs.iter().enumerate() {
            write!(f, "  {:>3}. {}", i + 1, song.title)?;
            if let Some(views) = song.views {
                write!(f, "  ({views} views)")?;
            }
            writeln!(f)?;
        }

        Ok(())
    }
}

/// Display wrapper for meter/rhythm analysis alongside song lyrics.
///
/// Requires the `stress` feature.
#[cfg(feature = "stress")]
#[derive(Debug)]
pub struct MeterDisplay<'a>(pub &'a Song, pub &'a SongRhythm);

#[cfg(feature = "stress")]
impl fmt::Display for MeterDisplay<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let song = self.0;
        let rhythm = self.1;

        writeln!(f, "{rhythm}")?;
        writeln!(f)?;

        // Walk through lines in the same order as collect_stressed
        let mut rhythm_idx = 0;
        for section in &song.sections {
            if let Some(header) = &section.header {
                writeln!(f, "{}", header.raw)?;
            }
            for line in &section.lines {
                if line.lyrics.trim().is_empty() {
                    continue;
                }
                if let Some(lr) = rhythm.lines.get(rhythm_idx) {
                    fmt_meter_line(f, line, lr)?;
                    rhythm_idx += 1;
                }
            }
            writeln!(f)?;
        }

        Ok(())
    }
}

#[cfg(feature = "stress")]
fn fmt_meter_line(f: &mut fmt::Formatter<'_>, line: &SongLine, lr: &LineRhythm) -> fmt::Result {
    // Skip very short lines (section labels, interjections) — not useful for rhythm
    if lr.syllable_count < 3 {
        return Ok(());
    }
    let trimmed = line.lyrics.trim_end();
    if !trimmed.is_empty() {
        writeln!(f, "{trimmed}")?;
    }
    writeln!(f, "{lr}")?;
    Ok(())
}
