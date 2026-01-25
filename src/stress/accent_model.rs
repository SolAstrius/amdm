use std::collections::HashMap;
use std::path::Path;

use ort::session::Session;
use ort::value::TensorRef;

use super::char_tokenizer::CharTokenizer;
use super::softmax::softmax_2d;

/// Character-level accent placement model.
/// Architecture: RoFormer with 3 labels: NO(0), STRESS_PRIMARY(1), STRESS_SECONDARY(2).
pub struct AccentModel {
    session: Session,
    tokenizer: CharTokenizer,
    id2label: HashMap<i64, String>,
}

impl std::fmt::Debug for AccentModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AccentModel")
            .field("id2label", &self.id2label)
            .finish_non_exhaustive()
    }
}

const CONFIDENCE_THRESHOLD: f32 = 0.55;

impl AccentModel {
    pub fn load(model_dir: &Path) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let session = Session::builder()?
            .with_intra_threads(1)?
            .commit_from_file(model_dir.join("model.onnx"))?;

        let tokenizer = CharTokenizer::from_vocab_file(&model_dir.join("vocab.txt"))?;

        let config: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(model_dir.join("config.json"))?)?;

        let mut id2label = HashMap::new();
        if let Some(map) = config.get("id2label").and_then(|v| v.as_object()) {
            for (k, v) in map {
                let id: i64 = k.parse()?;
                let label = v.as_str().unwrap_or("").to_string();
                id2label.insert(id, label);
            }
        }

        Ok(Self {
            session,
            tokenizer,
            id2label,
        })
    }

    /// Place stress on a word. Returns the word with '+' before the stressed vowel.
    pub fn put_accent(&mut self, word: &str) -> String {
        let encoded = self.tokenizer.encode(word);
        let seq_len = encoded.input_ids.len();

        let Ok(input_ids) =
            TensorRef::from_array_view(([1, seq_len], encoded.input_ids.as_slice()))
        else {
            return word.to_string();
        };
        let Ok(token_type_ids) =
            TensorRef::from_array_view(([1, seq_len], encoded.token_type_ids.as_slice()))
        else {
            return word.to_string();
        };
        let Ok(attention_mask) =
            TensorRef::from_array_view(([1, seq_len], encoded.attention_mask.as_slice()))
        else {
            return word.to_string();
        };

        let outputs =
            match self
                .session
                .run(ort::inputs![input_ids, token_type_ids, attention_mask])
            {
                Ok(o) => o,
                Err(_) => return word.to_string(),
            };

        let (dims, logits_flat) = match outputs[0].try_extract_tensor::<f32>() {
            Ok(v) => v,
            Err(_) => return word.to_string(),
        };

        // dims = [1, seq_len, num_classes]
        let num_classes = *dims.last().unwrap_or(&3) as usize;
        let probs = softmax_2d(logits_flat, num_classes);

        // Skip [bos] (index 0) and [eos] (last index) — characters are at indices 1..seq_len-1.
        let lower = word.to_lowercase();
        let chars: Vec<char> = lower.chars().collect();
        let mut stress_pos: Option<usize> = None;
        let mut best_score = 0.0f32;

        for (char_idx, &ch) in chars.iter().enumerate() {
            let token_idx = char_idx + 1; // +1 for [bos]
            if token_idx >= seq_len - 1 {
                break;
            }

            let row_start = token_idx * num_classes;
            let label_id = (0..num_classes)
                .max_by(|&a, &b| {
                    probs[row_start + a]
                        .partial_cmp(&probs[row_start + b])
                        .unwrap()
                })
                .unwrap_or(0);
            let score = probs[row_start + label_id];
            let label = self
                .id2label
                .get(&(label_id as i64))
                .map(|s| s.as_str())
                .unwrap_or("NO");

            if label == "STRESS_PRIMARY"
                && score >= CONFIDENCE_THRESHOLD
                && is_vowel(ch)
                && score > best_score
            {
                best_score = score;
                stress_pos = Some(char_idx);
            }
        }

        match stress_pos {
            Some(pos) => insert_stress_mark(word, pos),
            None => word.to_string(),
        }
    }
}

fn is_vowel(ch: char) -> bool {
    matches!(
        ch,
        'а' | 'е' | 'ё' | 'и' | 'о' | 'у' | 'ы' | 'э' | 'ю' | 'я'
    )
}

/// Insert '+' before the stressed vowel position (counting in the original casing).
fn insert_stress_mark(word: &str, stressed_char_idx: usize) -> String {
    let mut result = String::with_capacity(word.len() + 1);
    for (i, ch) in word.chars().enumerate() {
        if i == stressed_char_idx {
            result.push('+');
        }
        result.push(ch);
    }
    result
}
