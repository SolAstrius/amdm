use scraper::{Html, Selector};

use crate::error::{AmdmError, Result};
use crate::model::chord::ChordAnnotation;
use crate::model::song::*;
use crate::model::types::*;
use crate::parse::chord::parse_chord;

fn sel(s: &str) -> Result<Selector> {
    Selector::parse(s).map_err(|_| AmdmError::Selector(s.into()))
}

fn parse_section_header(text: &str) -> Option<SectionHeader> {
    let trimmed = text.trim();
    if !trimmed.starts_with('[') {
        return None;
    }
    let end = trimmed.find(']')?;
    let inside = &trimmed[1..end];

    let (kind_str, number) = if let Some(pos) = inside.rfind(|c: char| c.is_ascii_digit()) {
        let digit_start = inside[..=pos]
            .rfind(|c: char| !c.is_ascii_digit())
            .map(|p| p + 1)
            .unwrap_or(0);
        let num_str = &inside[digit_start..=pos];
        let kind_part = inside[..digit_start].trim();
        let num = num_str.parse::<u8>().ok();
        if kind_part.is_empty() {
            (inside, None)
        } else {
            (kind_part, num)
        }
    } else {
        (inside, None)
    };

    let kind = kind_str
        .parse::<SectionKind>()
        .unwrap_or_else(|_| SectionKind::Other(kind_str.to_string()));

    Some(SectionHeader {
        kind,
        number,
        raw: trimmed.to_string(),
    })
}

/// Intermediate line representation during parsing.
struct RawLine {
    text: String,
    chords: Vec<(usize, ChordAnnotation)>,
}

impl RawLine {
    fn new() -> Self {
        Self {
            text: String::new(),
            chords: Vec::new(),
        }
    }

    fn is_chord_only(&self) -> bool {
        !self.chords.is_empty() && self.text.trim().is_empty()
    }

    fn is_blank(&self) -> bool {
        self.chords.is_empty() && self.text.trim().is_empty()
    }
}

/// Pair chord-only lines with the lyric line below them.
fn pair_lines(raw_lines: Vec<RawLine>) -> Vec<SongLine> {
    let mut result = Vec::new();
    let mut i = 0;
    while i < raw_lines.len() {
        if raw_lines[i].is_chord_only() {
            let chords: Vec<ChordPlacement> = raw_lines[i]
                .chords
                .iter()
                .map(|(col, ann)| ChordPlacement {
                    chord: ann.clone(),
                    column: *col,
                })
                .collect();

            if i + 1 < raw_lines.len()
                && !raw_lines[i + 1].is_chord_only()
                && !raw_lines[i + 1].is_blank()
            {
                result.push(SongLine {
                    lyrics: raw_lines[i + 1].text.clone(),
                    chords,
                });
                i += 2;
            } else {
                result.push(SongLine {
                    lyrics: String::new(),
                    chords,
                });
                i += 1;
            }
        } else {
            let chords: Vec<ChordPlacement> = raw_lines[i]
                .chords
                .iter()
                .map(|(col, ann)| ChordPlacement {
                    chord: ann.clone(),
                    column: *col,
                })
                .collect();
            result.push(SongLine {
                lyrics: raw_lines[i].text.clone(),
                chords,
            });
            i += 1;
        }
    }
    result
}

/// Accumulates state while walking the <pre> DOM tree.
struct PreWalker {
    sections: Vec<SongSection>,
    current_raw_lines: Vec<RawLine>,
    current_header: Option<SectionHeader>,
    current_line: RawLine,
    current_col: usize,
    unique_chords: Vec<String>,
    seen_chords: std::collections::HashSet<String>,
}

impl PreWalker {
    fn new() -> Self {
        Self {
            sections: Vec::new(),
            current_raw_lines: Vec::new(),
            current_header: None,
            current_line: RawLine::new(),
            current_col: 0,
            unique_chords: Vec::new(),
            seen_chords: std::collections::HashSet::new(),
        }
    }

    fn finalize_line(&mut self) {
        let finished = std::mem::replace(&mut self.current_line, RawLine::new());
        self.current_raw_lines.push(finished);
        self.current_col = 0;
    }

    fn finalize_section(&mut self) {
        if !self.current_line.text.is_empty() || !self.current_line.chords.is_empty() {
            self.finalize_line();
        }
        if self.current_header.is_some() || !self.current_raw_lines.is_empty() {
            let lines = pair_lines(std::mem::take(&mut self.current_raw_lines));
            self.sections.push(SongSection {
                header: self.current_header.take(),
                lines,
            });
        }
    }

    fn walk_children(&mut self, node: ego_tree::NodeRef<scraper::Node>) {
        for child in node.children() {
            let value = child.value();
            if let Some(text) = value.as_text() {
                let text_str: &str = text;
                let parts: Vec<&str> = text_str.split('\n').collect();
                for (i, part) in parts.iter().enumerate() {
                    if let Some(header) = parse_section_header(part) {
                        self.finalize_section();
                        self.current_header = Some(header);
                    } else {
                        self.current_line.text.push_str(part);
                        self.current_col += part.chars().count();
                    }

                    if i < parts.len() - 1 {
                        self.finalize_line();
                    }
                }
            } else if value.is_element() {
                let el = scraper::ElementRef::wrap(child).unwrap();

                if el.value().classes().any(|c| c == "podbor__keyword") {
                    let header_text = el.text().collect::<String>();
                    if let Some(header) = parse_section_header(&header_text) {
                        self.finalize_section();
                        self.current_header = Some(header);
                    }
                } else if el.value().attr("data-chord").is_some() {
                    let data_chord = el.value().attr("data-chord").unwrap();
                    if self.seen_chords.insert(data_chord.to_string()) {
                        self.unique_chords.push(data_chord.to_string());
                    }
                    let display_text = el.text().collect::<String>();
                    let display_width = display_text.chars().count();

                    match parse_chord(data_chord) {
                        Ok(annotation) => {
                            self.current_line
                                .chords
                                .push((self.current_col, annotation));
                        }
                        Err(_) => {
                            self.current_line.text.push_str(&display_text);
                        }
                    }
                    self.current_col += display_width;
                } else {
                    // Wrapper div (e.g. podbor__pripev) — recurse into children
                    self.walk_children(child);
                }
            }
        }
    }
}

pub fn parse_song_page(
    html: &str,
    artist_slug: ArtistSlug,
    song_id: SongId,
    song_slug: SongSlug,
) -> Result<Song> {
    let doc = Html::parse_document(html);

    // Parse h1 for artist + title
    let h1_sel = sel("h1")?;
    let h1 = doc
        .select(&h1_sel)
        .next()
        .ok_or(AmdmError::ElementNotFound("h1"))?;
    let h1_text = h1.text().collect::<String>();
    let h1_text = h1_text.trim();

    let (artist, mut title) = h1_text
        .split_once(" - ")
        .ok_or_else(|| AmdmError::UnexpectedStructure("h1 missing ' - ' separator".into()))?;
    let artist = artist.trim().to_string();
    let title_str = title.trim();

    let is_new;
    let clean_title;
    if let Some(stripped) = title_str.strip_suffix("новинка") {
        is_new = true;
        title = stripped.trim();
    } else {
        is_new = false;
        title = title_str;
    }
    if let Some(stripped) = title.strip_suffix(", аккорды") {
        clean_title = stripped.trim().to_string();
    } else if let Some(stripped) = title.strip_suffix(",\n                    аккорды") {
        clean_title = stripped.trim().to_string();
    } else {
        let t = title.to_string();
        clean_title = t
            .split(",")
            .next()
            .map(|s| s.trim().to_string())
            .unwrap_or(t);
    }

    // Parse the main <pre> content
    let pre_sel = sel("pre.podbor__text")?;
    let pre = doc
        .select(&pre_sel)
        .next()
        .ok_or(AmdmError::ElementNotFound("pre.podbor__text"))?;

    let mut walker = PreWalker::new();
    walker.walk_children(*pre);
    walker.finalize_section();

    // Parse author comment
    let comment_sel = sel("pre.b-podbor__comment")?;
    let comment = doc.select(&comment_sel).next().map(|el| AuthorComment {
        text: el.text().collect::<String>().trim().to_string(),
    });

    // Parse tonality
    let tonality = doc
        .root_element()
        .text()
        .collect::<String>()
        .lines()
        .find(|line| line.contains("Тональность"))
        .and_then(|line| line.split(':').nth(1)?.trim().parse::<i8>().ok())
        .and_then(|v| Tonality::try_new(v).ok());

    Ok(Song {
        artist,
        title: clean_title,
        artist_slug,
        song_id,
        song_slug,
        sections: walker.sections,
        comment,
        unique_chords: walker.unique_chords,
        meta: SongMeta {
            views: None,
            tonality,
            is_new,
        },
    })
}
