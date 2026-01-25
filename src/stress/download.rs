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

/// Get the cache directory for model files.
pub fn cache_dir() -> PathBuf {
    dirs::cache_dir()
        .unwrap_or_else(|| PathBuf::from("/tmp"))
        .join("amdm")
        .join("models")
}

/// Ensure all model files are downloaded. Returns the cache directory path.
pub async fn ensure_models(client: &reqwest::Client) -> Result<PathBuf, Box<dyn std::error::Error + Send + Sync>> {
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

/// Get path to a model file within the cache.
pub fn model_path(base: &Path, relative: &str) -> PathBuf {
    base.join(relative)
}
