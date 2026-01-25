//! Model file downloading utilities.
//!
//! This module handles downloading the neural network models required by
//! [`StressEngine`](super::StressEngine). Models are downloaded from HuggingFace
//! and cached locally.

use std::fs;
use std::path::{Path, PathBuf};

const HF_BASE: &str = "https://huggingface.co/ruaccent/accentuator/resolve/main";

/// All files needed for the stress engine.
const MODEL_FILES: &[&str] = &[
    // Accent model (char-level RoFormer)
    "nn/nn_accent/model.onnx",
    "nn/nn_accent/config.json",
    "nn/nn_accent/vocab.txt",
    // Stress usage predictor (BERT token classification)
    "nn/nn_stress_usage_predictor/model.onnx",
    "nn/nn_stress_usage_predictor/config.json",
    "nn/nn_stress_usage_predictor/tokenizer.json",
    // Yo homograph resolver (DistilBERT token classification)
    "nn/nn_yo_homograph_resolver/model.onnx",
    "nn/nn_yo_homograph_resolver/config.json",
    "nn/nn_yo_homograph_resolver/tokenizer.json",
    // Omograph model (NLI, turbo variant)
    "nn/nn_omograph/tiny/model.onnx",
    "nn/nn_omograph/tiny/config.json",
    "nn/nn_omograph/tiny/tokenizer.json",
    // Dictionaries
    "dictionary/accents.json.gz",
    "dictionary/accents_nn.json.gz",
    "dictionary/omographs.json.gz",
    "dictionary/yo_words.json.gz",
    "dictionary/yo_homographs.json.gz",
];

/// Returns the cache directory for model files.
///
/// The default location is platform-dependent:
/// - Linux: `~/.cache/amdm/models/`
/// - macOS: `~/Library/Caches/amdm/models/`
/// - Windows: `%LOCALAPPDATA%\amdm\models\`
///
/// Falls back to `/tmp/amdm/models/` if the cache directory cannot be determined.
///
/// # Example
///
/// ```
/// use amdm::stress::download::cache_dir;
///
/// let dir = cache_dir();
/// println!("Models will be stored in: {}", dir.display());
/// ```
pub fn cache_dir() -> PathBuf {
    dirs::cache_dir()
        .unwrap_or_else(|| PathBuf::from("/tmp"))
        .join("amdm")
        .join("models")
}

/// Downloads all required model files if not already cached.
///
/// This function checks which files are missing and downloads them from
/// HuggingFace. Progress is printed to stderr. Returns the cache directory
/// path on success.
///
/// # Errors
///
/// Returns an error if:
/// - Network request fails
/// - Server returns non-2xx status
/// - Cannot create cache directories
/// - Cannot write files to disk
///
/// # Example
///
/// ```no_run
/// # fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
/// # tokio_test::block_on(async {
/// use amdm::stress::download::ensure_models;
///
/// let client = reqwest::Client::new();
/// let model_dir = ensure_models(&client).await?;
///
/// println!("Models ready at: {}", model_dir.display());
/// # Ok(())
/// # })
/// # }
/// ```
pub async fn ensure_models(
    client: &reqwest::Client,
) -> Result<PathBuf, Box<dyn std::error::Error + Send + Sync>> {
    let base = cache_dir();

    let mut missing: Vec<&str> = Vec::new();
    for &file in MODEL_FILES {
        let local = base.join(file);
        if !local.exists() {
            missing.push(file);
        }
    }

    if missing.is_empty() {
        return Ok(base);
    }

    eprintln!("Downloading stress models ({} files)...", missing.len());

    for file in missing {
        let url = format!("{HF_BASE}/{file}");
        let local = base.join(file);

        if let Some(parent) = local.parent() {
            fs::create_dir_all(parent)?;
        }

        eprint!("  {file}...");
        let resp = client.get(&url).send().await?;
        if !resp.status().is_success() {
            return Err(format!("Failed to download {file}: HTTP {}", resp.status()).into());
        }
        let bytes = resp.bytes().await?;
        fs::write(&local, &bytes)?;
        eprintln!(" {}KB", bytes.len() / 1024);
    }

    eprintln!("Models ready.");
    Ok(base)
}

/// Constructs a path to a model file within the cache directory.
///
/// # Example
///
/// ```
/// use amdm::stress::download::{cache_dir, model_path};
///
/// let base = cache_dir();
/// let vocab_path = model_path(&base, "nn/nn_accent/vocab.txt");
/// ```
pub fn model_path(base: &Path, relative: &str) -> PathBuf {
    base.join(relative)
}
