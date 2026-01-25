use std::fmt;

const VOWELS: &[char] = &[
    'а', 'е', 'ё', 'и', 'о', 'у', 'ы', 'э', 'ю', 'я',
    'А', 'Е', 'Ё', 'И', 'О', 'У', 'Ы', 'Э', 'Ю', 'Я',
];

fn is_vowel(c: char) -> bool {
    VOWELS.contains(&c)
}

// ── Syllabification ──────────────────────────────────────────────

/// A syllable with its text and whether it carries stress.
#[derive(Debug, Clone)]
pub struct Syllable {
    pub text: String,
    pub stressed: bool,
}

/// Syllabify a single word in `+`-notation (stress mark before vowel).
/// Returns syllables split at vowel boundaries with onset maximization.
pub fn syllabify_word(word: &str) -> Vec<Syllable> {
    let chars: Vec<char> = word.chars().collect();
    if chars.is_empty() {
        return Vec::new();
    }

    // Strip '+' marks and record which vowel index is stressed.
    let mut clean: Vec<char> = Vec::with_capacity(chars.len());
    let mut stressed_vowel_idx: Option<usize> = None;
    let mut vowel_count = 0;
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '+' {
            if i + 1 < chars.len() {
                stressed_vowel_idx = Some(vowel_count);
                clean.push(chars[i + 1]);
                if is_vowel(chars[i + 1]) {
                    vowel_count += 1;
                }
                i += 2;
                continue;
            }
        }
        if is_vowel(chars[i]) {
            vowel_count += 1;
        }
        clean.push(chars[i]);
        i += 1;
    }

    // ё is always stressed if no explicit mark
    if stressed_vowel_idx.is_none() {
        let mut vi = 0;
        for &c in &clean {
            if is_vowel(c) {
                if c == 'ё' || c == 'Ё' {
                    stressed_vowel_idx = Some(vi);
                    break;
                }
                vi += 1;
            }
        }
    }

    let vowel_positions: Vec<usize> = clean
        .iter()
        .enumerate()
        .filter(|(_, c)| is_vowel(**c))
        .map(|(i, _)| i)
        .collect();

    if vowel_positions.is_empty() {
        // No vowels (e.g. "в", "к") — consonant-only token, not a syllable
        return vec![Syllable {
            text: clean.into_iter().collect(),
            stressed: false,
        }];
    }

    // Onset maximization: consonant clusters between vowels are split so
    // as many consonants as possible attach to the following syllable.
    // Of N consonants between two vowels, the first stays with the previous
    // syllable and the rest go to the next.
    let mut boundaries: Vec<usize> = Vec::new();
    for w in vowel_positions.windows(2) {
        let (v1, v2) = (w[0], w[1]);
        let between = v2 - v1 - 1;
        if between <= 1 {
            boundaries.push(v1 + 1);
        } else {
            boundaries.push(v1 + 2);
        }
    }

    let mut syllables = Vec::with_capacity(vowel_positions.len());
    let mut start = 0;
    for (syl_idx, &boundary) in boundaries.iter().enumerate() {
        let text: String = clean[start..boundary].iter().collect();
        let stressed = stressed_vowel_idx == Some(syl_idx);
        syllables.push(Syllable { text, stressed });
        start = boundary;
    }
    // Last syllable
    let text: String = clean[start..].iter().collect();
    let stressed = stressed_vowel_idx == Some(vowel_positions.len() - 1);
    syllables.push(Syllable { text, stressed });

    syllables
}

/// Syllabify an entire line in `+`-notation.
pub fn syllabify_line(line: &str) -> Vec<Syllable> {
    let mut result = Vec::new();
    for token in line.split_whitespace() {
        if token.chars().all(|c| !c.is_alphanumeric() && c != '+') {
            continue;
        }
        let trimmed: String = token
            .chars()
            .filter(|c| c.is_alphabetic() || *c == '+')
            .collect();
        if !trimmed.is_empty() {
            result.extend(syllabify_word(&trimmed));
        }
    }
    result
}

// ── Stress pattern ───────────────────────────────────────────────

/// A syllable's stress status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Beat {
    Unstressed, // ∪
    Stressed,   // —
}

impl fmt::Display for Beat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Beat::Unstressed => write!(f, "∪"),
            Beat::Stressed => write!(f, "—"),
        }
    }
}

/// Extract the stress pattern from a line in `+`-notation.
/// Each element corresponds to one vowel-bearing syllable.
pub fn stress_pattern(line: &str) -> Vec<Beat> {
    syllabify_line(line)
        .into_iter()
        .filter(|s| s.text.chars().any(|c| is_vowel(c)))
        .map(|s| if s.stressed { Beat::Stressed } else { Beat::Unstressed })
        .collect()
}

/// Format a pattern as a string of ∪ and —.
pub fn pattern_str(pattern: &[Beat]) -> String {
    pattern.iter().map(|b| match b {
        Beat::Unstressed => '∪',
        Beat::Stressed => '—',
    }).collect()
}

// ── Rhythm analysis ──────────────────────────────────────────────

/// A named classical foot, if one is recognizable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Foot {
    Iamb,       // ∪—
    Trochee,    // —∪
    Spondee,    // ——
    Pyrrhic,    // ∪∪
    Dactyl,     // —∪∪
    Amphibrach, // ∪—∪
    Anapest,    // ∪∪—
    Tribrach,   // ∪∪∪
    Molossus,   // ———
    Bacchius,   // ∪——
    Antibacchius,// ——∪
    Cretic,     // —∪—
}

impl Foot {
    fn beats(self) -> &'static [Beat] {
        use Beat::*;
        match self {
            Foot::Iamb => &[Unstressed, Stressed],
            Foot::Trochee => &[Stressed, Unstressed],
            Foot::Spondee => &[Stressed, Stressed],
            Foot::Pyrrhic => &[Unstressed, Unstressed],
            Foot::Dactyl => &[Stressed, Unstressed, Unstressed],
            Foot::Amphibrach => &[Unstressed, Stressed, Unstressed],
            Foot::Anapest => &[Unstressed, Unstressed, Stressed],
            Foot::Tribrach => &[Unstressed, Unstressed, Unstressed],
            Foot::Molossus => &[Stressed, Stressed, Stressed],
            Foot::Bacchius => &[Unstressed, Stressed, Stressed],
            Foot::Antibacchius => &[Stressed, Stressed, Unstressed],
            Foot::Cretic => &[Stressed, Unstressed, Stressed],
        }
    }

    fn symbol(self) -> &'static str {
        match self {
            Foot::Iamb => "∪—",
            Foot::Trochee => "—∪",
            Foot::Spondee => "——",
            Foot::Pyrrhic => "∪∪",
            Foot::Dactyl => "—∪∪",
            Foot::Amphibrach => "∪—∪",
            Foot::Anapest => "∪∪—",
            Foot::Tribrach => "∪∪∪",
            Foot::Molossus => "———",
            Foot::Bacchius => "∪——",
            Foot::Antibacchius => "——∪",
            Foot::Cretic => "—∪—",
        }
    }

}

impl fmt::Display for Foot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.symbol())
    }
}

const DUPLE_FEET: &[Foot] = &[Foot::Iamb, Foot::Trochee, Foot::Spondee, Foot::Pyrrhic];
const TRIPLE_FEET: &[Foot] = &[
    Foot::Dactyl, Foot::Amphibrach, Foot::Anapest,
    Foot::Tribrach, Foot::Molossus, Foot::Bacchius,
    Foot::Antibacchius, Foot::Cretic,
];

/// Try to detect the repeating foot size (2 or 3) in a pattern.
/// Returns the foot size that produces the most consistent parse.
fn detect_foot_size(pattern: &[Beat]) -> usize {
    if pattern.len() < 2 {
        return 2;
    }

    // Score each foot size by how "regular" the resulting parse is.
    // Regularity = how many feet repeat the same pattern.
    let score = |size: usize| -> usize {
        let chunks: Vec<&[Beat]> = pattern.chunks(size).collect();
        if chunks.len() < 2 {
            return 0;
        }
        // Count how many chunks match the most common chunk
        let mut counts = std::collections::HashMap::new();
        for chunk in &chunks {
            *counts.entry(*chunk).or_insert(0usize) += 1;
        }
        *counts.values().max().unwrap_or(&0)
    };

    let s2 = score(2);
    let s3 = score(3);

    // Prefer triple if it's clearly better, otherwise default to duple
    if s3 > s2 + 1 { 3 } else { 2 }
}

/// Parse a pattern into feet.
fn parse_feet(pattern: &[Beat]) -> Vec<Foot> {
    if pattern.is_empty() {
        return Vec::new();
    }

    let foot_size = detect_foot_size(pattern);
    let catalog: &[Foot] = if foot_size == 3 { TRIPLE_FEET } else { DUPLE_FEET };

    let mut feet = Vec::new();
    for chunk in pattern.chunks(foot_size) {
        let foot = catalog
            .iter()
            .find(|f| f.beats().starts_with(chunk) || f.beats() == chunk)
            .copied()
            .unwrap_or(if foot_size == 3 { Foot::Tribrach } else { Foot::Pyrrhic });
        feet.push(foot);
    }
    feet
}

/// Analysis of a single line's rhythm.
#[derive(Debug, Clone)]
pub struct LineRhythm {
    pub pattern: Vec<Beat>,
    pub feet: Vec<Foot>,
    pub syllable_count: usize,
}

impl fmt::Display for LineRhythm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Show the raw pattern
        write!(f, "{}", pattern_str(&self.pattern))?;
        if !self.feet.is_empty() {
            write!(f, "  [")?;
            for (i, foot) in self.feet.iter().enumerate() {
                if i > 0 { write!(f, "|")?; }
                write!(f, "{foot}")?;
            }
            write!(f, "]")?;
        }
        Ok(())
    }
}

/// Analyze a single line from `+`-notation stressed text.
pub fn analyze_line(stressed_line: &str) -> LineRhythm {
    let pattern = stress_pattern(stressed_line);
    let feet = parse_feet(&pattern);
    let syllable_count = pattern.len();
    LineRhythm { pattern, feet, syllable_count }
}

/// Summary of a song's rhythmic structure.
#[derive(Debug, Clone)]
pub struct SongRhythm {
    pub lines: Vec<LineRhythm>,
    /// Most common foot across all lines, if one dominates.
    pub dominant_foot: Option<Foot>,
    /// How much of the song uses the dominant foot (0.0–1.0).
    pub regularity: f32,
}

impl fmt::Display for SongRhythm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(foot) = self.dominant_foot {
            write!(f, "Rhythm: {foot}")?;
            if self.regularity < 0.6 {
                write!(f, " (mixed)")?;
            }
        } else {
            write!(f, "Rhythm: irregular")?;
        }
        Ok(())
    }
}

/// Analyze rhythm across all lines of a song.
/// Input: lines in `+`-notation (output of StressEngine::process).
pub fn analyze_song(stressed_lines: &[&str]) -> SongRhythm {
    let lines: Vec<LineRhythm> = stressed_lines
        .iter()
        .map(|line| analyze_line(line))
        .collect();

    // Count total occurrences of each foot type, skipping short lines (< 3 syllables).
    let mut foot_counts: std::collections::HashMap<Foot, usize> = std::collections::HashMap::new();
    let mut total_feet = 0;
    for lr in &lines {
        if lr.syllable_count < 3 {
            continue;
        }
        for &foot in &lr.feet {
            *foot_counts.entry(foot).or_insert(0) += 1;
            total_feet += 1;
        }
    }

    let (dominant_foot, regularity) = foot_counts
        .iter()
        .max_by_key(|&(_, count)| *count)
        .map(|(&foot, &count)| {
            let reg = if total_feet > 0 { count as f32 / total_feet as f32 } else { 0.0 };
            (Some(foot), reg)
        })
        .unwrap_or((None, 0.0));

    SongRhythm { lines, dominant_foot, regularity }
}
