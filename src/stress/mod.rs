//! Russian text stress marking using neural network models.
//!
//! This module provides automatic stress placement for Russian text using
//! the [RUAccent](https://github.com/ruaccent) neural network models. It handles:
//!
//! - **Stress placement**: Adding stress marks to polysyllabic words
//! - **Homograph resolution**: Disambiguating words with multiple stress patterns
//! - **Yo restoration**: Converting `e` to `yo` where appropriate
//!
//! # Model Files
//!
//! The stress engine requires model files that are automatically downloaded on first use.
//! Models are cached in the system cache directory (typically `~/.cache/amdm/models/`).
//!
//! Use [`download::ensure_models`] to download models, or [`download::cache_dir`]
//! to get the expected model directory path.
//!
//! # Stress Notation
//!
//! Stressed vowels are marked with a `+` character before the vowel:
//! - `"privet"` becomes `"priv+et"`
//! - `"moloko"` becomes `"molok+o"`
//!
//! Use [`stress_marks_to_acute`] to convert to Unicode combining acute accents.
//!
//! # Example
//!
//! ```no_run
//! # fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
//! use amdm::stress::{StressEngine, download, stress_marks_to_acute};
//!
//! // Ensure models are downloaded
//! let client = reqwest::Client::new();
//! let model_dir = tokio::runtime::Runtime::new()?
//!     .block_on(download::ensure_models(&client))?;
//!
//! // Load the stress engine
//! let mut engine = StressEngine::load(&model_dir)?;
//!
//! // Process text
//! let stressed = engine.process("Ya lyublyu tebya");
//! println!("{}", stressed);
//!
//! // Convert to Unicode accents for display
//! let with_accents = stress_marks_to_acute(&stressed);
//! println!("{}", with_accents);
//! # Ok(())
//! # }
//! ```

pub mod accent_model;
pub mod char_tokenizer;
pub mod download;
pub mod meter;
pub mod omograph_model;
pub mod softmax;
pub mod text_preprocess;
pub mod token_classifier;

use std::collections::HashMap;
use std::io::Read;
use std::path::Path;

use accent_model::AccentModel;
use omograph_model::OmographModel;
use token_classifier::TokenClassifier;

/// The full RUAccent stress engine.
///
/// Orchestrates multiple neural network models and dictionaries to add
/// stress marks to Russian text. The processing pipeline:
///
/// 1. **Yo resolution**: Restore yo in words where it was written as e
/// 2. **Homograph resolution**: Choose correct stress for words with multiple patterns
/// 3. **Accent placement**: Add stress marks using dictionary lookup or neural model
///
/// # Example
///
/// ```no_run
/// # fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
/// use amdm::stress::{StressEngine, download};
///
/// let model_dir = download::cache_dir();
/// let mut engine = StressEngine::load(&model_dir)?;
///
/// // Process a sentence
/// let result = engine.process("Mama myla ramu");
/// println!("{}", result);
///
/// // Works with multiple sentences
/// let text = "Privet mir. Kak dela?";
/// let stressed = engine.process(text);
/// # Ok(())
/// # }
/// ```
pub struct StressEngine {
    accent_model: AccentModel,
    yo_model: TokenClassifier,
    omograph_model: OmographModel,
    accents_dict: HashMap<String, String>,
    omographs_dict: HashMap<String, Vec<String>>,
    yo_words: HashMap<String, String>,
    #[allow(dead_code)]
    yo_homographs: HashMap<String, Vec<String>>,
}

impl std::fmt::Debug for StressEngine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StressEngine")
            .field("accents_dict_len", &self.accents_dict.len())
            .field("omographs_dict_len", &self.omographs_dict.len())
            .field("yo_words_len", &self.yo_words.len())
            .finish_non_exhaustive()
    }
}

impl StressEngine {
    /// Load all models and dictionaries from the given base directory.
    ///
    /// The directory should contain the model structure as downloaded by
    /// [`download::ensure_models`]. This includes:
    /// - `nn/nn_accent/` - Character-level accent model
    /// - `nn/nn_yo_homograph_resolver/` - Yo homograph classifier
    /// - `nn/nn_omograph/tiny/` - Stress homograph resolver
    /// - `dictionary/` - Accent and homograph dictionaries
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - Model files are missing or corrupted
    /// - ONNX runtime fails to load models
    /// - Dictionary JSON files cannot be parsed
    ///
    /// # Example
    ///
    /// ```no_run
    /// # fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    /// use amdm::stress::{StressEngine, download};
    /// use std::path::Path;
    ///
    /// // Using the default cache directory
    /// let engine = StressEngine::load(&download::cache_dir())?;
    ///
    /// // Or a custom path
    /// let engine = StressEngine::load(Path::new("/path/to/models"))?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn load(base: &Path) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        eprintln!("Loading stress models...");

        let accent_model = AccentModel::load(&base.join("nn/nn_accent"))?;
        let yo_model = TokenClassifier::load(&base.join("nn/nn_yo_homograph_resolver"))?;
        let omograph_model = OmographModel::load(&base.join("nn/nn_omograph/tiny"))?;

        let accents_dict = load_gzip_json_map(&base.join("dictionary/accents.json.gz"))?;
        let omographs_dict = load_gzip_json_map_vec(&base.join("dictionary/omographs.json.gz"))?;
        let yo_words = load_gzip_json_map(&base.join("dictionary/yo_words.json.gz"))?;
        let yo_homographs = load_gzip_json_map_vec(&base.join("dictionary/yo_homographs.json.gz"))?;

        eprintln!(
            "Stress engine ready ({} accent entries, {} omographs).",
            accents_dict.len(),
            omographs_dict.len()
        );

        Ok(Self {
            accent_model,
            yo_model,
            omograph_model,
            accents_dict,
            omographs_dict,
            yo_words,
            yo_homographs,
        })
    }

    /// Process text: add stress marks and resolve yo.
    ///
    /// Takes Russian text and returns it with stress marks added. Stress marks
    /// are placed as `+` before the stressed vowel.
    ///
    /// The engine handles:
    /// - Multiple sentences (split on `.!?`)
    /// - Punctuation preservation
    /// - Capitalization preservation
    /// - Non-Cyrillic text (passed through unchanged)
    ///
    /// # Example
    ///
    /// ```no_run
    /// # fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    /// use amdm::stress::{StressEngine, download};
    ///
    /// let mut engine = StressEngine::load(&download::cache_dir())?;
    ///
    /// // Full sentences preserve punctuation
    /// let result = engine.process("Kak tvoi dela?");
    /// println!("{}", result);
    ///
    /// // Preserves non-Cyrillic text
    /// let mixed = engine.process("Hello, mir!");
    /// assert!(mixed.contains("Hello")); // English unchanged
    /// # Ok(())
    /// # }
    /// ```
    pub fn process(&mut self, text: &str) -> String {
        let normalized = text_preprocess::normalize(text);
        let sentences = text_preprocess::split_sentences(&normalized);

        if sentences.is_empty() {
            return self.process_sentence(&normalized);
        }

        sentences
            .iter()
            .map(|s| self.process_sentence(s))
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn process_sentence(&mut self, sentence: &str) -> String {
        let (words, separators) = text_preprocess::split_words(sentence);
        if words.is_empty() {
            return sentence.to_string();
        }

        // Step 1: Resolve yo
        let words = self.process_yo(sentence, words);

        // Step 2: Resolve omographs
        let words = self.process_omographs(sentence, words);

        // Step 3: Place accents on all words
        let words = self.process_accents(words);

        text_preprocess::reconstruct(&words, &separators)
    }

    fn process_yo(&mut self, sentence: &str, mut words: Vec<String>) -> Vec<String> {
        let yo_entities = self.yo_model.predict(sentence);

        for entity in &yo_entities {
            if entity.label != "YO" {
                continue;
            }
            // Find matching word by position
            let lower = entity.word.to_lowercase();
            if let Some(yo_replacement) = self.yo_words.get(&lower) {
                for w in &mut words {
                    if w.to_lowercase() == lower {
                        *w = fix_capital(w, yo_replacement);
                    }
                }
            }
        }

        words
    }

    fn process_omographs(&mut self, sentence: &str, mut words: Vec<String>) -> Vec<String> {
        for w in &mut words {
            let lower = w.to_lowercase();
            if let Some(variants) = self.omographs_dict.get(&lower) {
                if variants.len() > 1 {
                    let best_idx = self.omograph_model.classify(sentence, variants);
                    if let Some(chosen) = variants.get(best_idx) {
                        *w = fix_capital(w, chosen);
                    }
                } else if let Some(only) = variants.first() {
                    *w = fix_capital(w, only);
                }
            }
        }
        words
    }

    fn process_accents(&mut self, mut words: Vec<String>) -> Vec<String> {
        for word in words.iter_mut() {
            // Skip punctuation
            if text_preprocess::is_punctuation(word) {
                continue;
            }

            // Skip non-Cyrillic
            if !text_preprocess::is_cyrillic_word(word) {
                continue;
            }

            // Already has stress mark from omograph resolution
            if word.contains('+') {
                continue;
            }

            let lower = word.to_lowercase();

            // Dictionary lookup first
            if let Some(stressed) = self.accents_dict.get(&lower) {
                *word = fix_capital(word, stressed);
                continue;
            }

            // Only use neural model for words with > 1 vowel
            if text_preprocess::count_vowels(&lower) <= 1 {
                continue;
            }

            // Neural accent model
            let stressed = self.accent_model.put_accent(word);
            *word = stressed;
        }
        words
    }
}

/// Preserve original capitalization when replacing a word.
fn fix_capital(original: &str, replacement: &str) -> String {
    let orig_chars: Vec<char> = original.chars().filter(|c| *c != '+').collect();
    let repl_chars: Vec<char> = replacement.chars().collect();

    let mut result = String::with_capacity(replacement.len());
    let mut orig_idx = 0;

    for &rc in &repl_chars {
        if rc == '+' {
            result.push('+');
            continue;
        }
        if orig_idx < orig_chars.len() && orig_chars[orig_idx].is_uppercase() {
            result.extend(rc.to_uppercase());
        } else {
            result.push(rc);
        }
        orig_idx += 1;
    }

    result
}

/// Convert '+' stress marks to combining acute accent (U+0301).
///
/// The `+` notation is useful for processing but harder to read. This function
/// converts to proper Unicode combining characters for display.
///
/// # Example
///
/// ```
/// use amdm::stress::stress_marks_to_acute;
///
/// let input = "priv+et";
/// let output = stress_marks_to_acute(input);
/// // The '+' is replaced with a combining acute on the following character
/// assert!(output.contains('\u{0301}'));
/// ```
pub fn stress_marks_to_acute(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '+' && i + 1 < chars.len() {
            // '+' before vowel -> put vowel then combining acute
            result.push(chars[i + 1]);
            result.push('\u{0301}'); // combining acute accent
            i += 2;
        } else {
            result.push(chars[i]);
            i += 1;
        }
    }
    result
}

fn load_gzip_json_map(
    path: &Path,
) -> Result<HashMap<String, String>, Box<dyn std::error::Error + Send + Sync>> {
    let file = std::fs::File::open(path)?;
    let mut decoder = flate2::read::GzDecoder::new(file);
    let mut json_str = String::new();
    decoder.read_to_string(&mut json_str)?;
    // Values can be either a plain string or a single-element array -- normalize both.
    let raw: HashMap<String, serde_json::Value> = serde_json::from_str(&json_str)?;
    let map = raw
        .into_iter()
        .filter_map(|(k, v)| {
            let s = match v {
                serde_json::Value::String(s) => s,
                serde_json::Value::Array(ref a) => a.first()?.as_str()?.to_owned(),
                _ => return None,
            };
            Some((k, s))
        })
        .collect();
    Ok(map)
}

fn load_gzip_json_map_vec(
    path: &Path,
) -> Result<HashMap<String, Vec<String>>, Box<dyn std::error::Error + Send + Sync>> {
    let file = std::fs::File::open(path)?;
    let mut decoder = flate2::read::GzDecoder::new(file);
    let mut json_str = String::new();
    decoder.read_to_string(&mut json_str)?;
    // Values can be either an array of strings or a plain string -- normalize both.
    let raw: HashMap<String, serde_json::Value> = serde_json::from_str(&json_str)?;
    let map = raw
        .into_iter()
        .filter_map(|(k, v)| {
            let vec = match v {
                serde_json::Value::Array(a) => a
                    .into_iter()
                    .filter_map(|v| v.as_str().map(str::to_owned))
                    .collect(),
                serde_json::Value::String(s) => vec![s],
                _ => return None,
            };
            Some((k, vec))
        })
        .collect();
    Ok(map)
}
