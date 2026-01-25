use regex::Regex;
use std::sync::LazyLock;

static NORMALIZE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"[^a-zA-Z0-9\sа-яА-ЯёЁ\u{2014}.,!?:;\u{201c}\u{201d}\u{2018}\u{2019}()\[\]«»\u{201e}\-]"#,
    )
    .unwrap()
});

static WORD_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\w+(?:\+\w+)*|[^\w\s]+").unwrap());

static SENTENCE_END_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[.!?…]+\s+").unwrap());

/// Normalize text: remove characters not in the allowed set.
pub fn normalize(text: &str) -> String {
    NORMALIZE_RE.replace_all(text, "").to_string()
}

/// Split text into sentences (simple heuristic — split on sentence-ending punctuation).
pub fn split_sentences(text: &str) -> Vec<String> {
    if text.trim().is_empty() {
        return Vec::new();
    }
    let parts: Vec<&str> = SENTENCE_END_RE.split(text).collect();
    parts
        .into_iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

/// Split a sentence into words and separators.
/// Returns (words, separators) where `separators[i]` is what's between `words[i]` and `words[i+1]`.
pub fn split_words(text: &str) -> (Vec<String>, Vec<String>) {
    let mut words = Vec::new();
    let mut separators = Vec::new();
    let mut last_end = 0;

    for m in WORD_RE.find_iter(text) {
        if last_end < m.start() {
            separators.push(text[last_end..m.start()].to_string());
        } else if !words.is_empty() {
            separators.push(String::new());
        }
        words.push(m.as_str().to_string());
        last_end = m.end();
    }

    // Trailing text after last word
    if last_end < text.len() {
        separators.push(text[last_end..].to_string());
    }

    (words, separators)
}

/// Reconstruct text from words and separators.
pub fn reconstruct(words: &[String], separators: &[String]) -> String {
    let mut result = String::new();
    for (i, word) in words.iter().enumerate() {
        result.push_str(word);
        if let Some(sep) = separators.get(i) {
            result.push_str(sep);
        }
    }
    result
}

/// Check if a word contains Cyrillic characters.
pub fn is_cyrillic_word(word: &str) -> bool {
    word.chars()
        .any(|c| matches!(c, 'а'..='я' | 'А'..='Я' | 'ё' | 'Ё'))
}

/// Count vowels in a Russian word.
pub fn count_vowels(word: &str) -> usize {
    const VOWELS: &[char] = &[
        'а', 'е', 'ё', 'и', 'о', 'у', 'ы', 'э', 'ю', 'я', 'А', 'Е', 'Ё', 'И', 'О', 'У', 'Ы', 'Э',
        'Ю', 'Я',
    ];
    word.chars().filter(|c| VOWELS.contains(c)).count()
}

/// Check if a string is punctuation only.
pub fn is_punctuation(word: &str) -> bool {
    word.chars().all(|c| !c.is_alphanumeric())
}
