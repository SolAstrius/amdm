use std::collections::HashMap;
use std::path::Path;

use ort::session::Session;
use ort::value::TensorRef;
use tokenizers::Tokenizer;

use super::softmax::softmax_2d;

/// Entity produced by token classification with subword aggregation.
#[derive(Debug, Clone)]
pub struct Entity {
    pub label: String,
    pub score: f32,
    pub word: String,
    pub start: usize,
    pub end: usize,
}

/// Generic token classification model with AVERAGE subword aggregation.
/// Used for both StressUsagePredictor and YoHomographModel.
pub struct TokenClassifier {
    session: Session,
    tokenizer: Tokenizer,
    id2label: HashMap<i64, String>,
}

impl std::fmt::Debug for TokenClassifier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TokenClassifier")
            .field("id2label", &self.id2label)
            .finish_non_exhaustive()
    }
}

impl TokenClassifier {
    pub fn load(model_dir: &Path) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let session = Session::builder()?
            .with_intra_threads(1)?
            .commit_from_file(model_dir.join("model.onnx"))?;

        let tokenizer = Tokenizer::from_file(model_dir.join("tokenizer.json"))
            .map_err(|e| format!("tokenizer load: {e}"))?;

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

    /// Run token classification on a sentence and return word-level entities.
    pub fn predict(&mut self, text: &str) -> Vec<Entity> {
        let encoding = match self.tokenizer.encode(text, false) {
            Ok(e) => e,
            Err(_) => return Vec::new(),
        };

        let ids: Vec<i64> = encoding.get_ids().iter().map(|&i| i as i64).collect();
        let mask: Vec<i64> = encoding
            .get_attention_mask()
            .iter()
            .map(|&i| i as i64)
            .collect();
        let type_ids: Vec<i64> = encoding.get_type_ids().iter().map(|&i| i as i64).collect();
        let seq_len = ids.len();

        let Ok(input_ids) = TensorRef::from_array_view(([1, seq_len], ids.as_slice())) else {
            return Vec::new();
        };
        let Ok(attention_mask) = TensorRef::from_array_view(([1, seq_len], mask.as_slice())) else {
            return Vec::new();
        };
        let Ok(token_type_ids) = TensorRef::from_array_view(([1, seq_len], type_ids.as_slice()))
        else {
            return Vec::new();
        };

        let outputs =
            match self
                .session
                .run(ort::inputs![input_ids, token_type_ids, attention_mask])
            {
                Ok(o) => o,
                Err(_) => return Vec::new(),
            };

        let (dims, logits_flat) = match outputs[0].try_extract_tensor::<f32>() {
            Ok(v) => v,
            Err(_) => return Vec::new(),
        };

        let num_classes = *dims.last().unwrap_or(&3) as usize;
        let probs = softmax_2d(logits_flat, num_classes);

        // Get offsets for mapping back to original text
        let offsets = encoding.get_offsets();
        let special_mask = encoding.get_special_tokens_mask();

        // Aggregate subword tokens to word-level using AVERAGE strategy.
        // Group tokens by detecting word boundaries via offset gaps.
        let mut entities = Vec::new();
        let mut group_scores: Vec<Vec<f32>> = Vec::new(); // scores per class accumulated
        let mut group_start: usize = 0;
        let mut group_end: usize = 0;
        let mut in_group = false;

        for idx in 0..seq_len {
            // Skip special tokens
            if special_mask[idx] == 1 {
                if in_group {
                    entities.push(finalize_group(
                        &group_scores,
                        &self.id2label,
                        text,
                        group_start,
                        group_end,
                        num_classes,
                    ));
                    group_scores.clear();
                    in_group = false;
                }
                continue;
            }

            let (tok_start, tok_end) = offsets[idx];

            // Detect new word boundary: gap between previous token end and current start
            let is_new_word = !in_group || tok_start > group_end;

            if is_new_word && in_group {
                entities.push(finalize_group(
                    &group_scores,
                    &self.id2label,
                    text,
                    group_start,
                    group_end,
                    num_classes,
                ));
                group_scores.clear();
            }

            if is_new_word {
                group_start = tok_start;
                in_group = true;
            }
            group_end = tok_end;

            let row = &probs[idx * num_classes..(idx + 1) * num_classes];
            group_scores.push(row.to_vec());
        }

        if in_group {
            entities.push(finalize_group(
                &group_scores,
                &self.id2label,
                text,
                group_start,
                group_end,
                num_classes,
            ));
        }

        entities
    }
}

fn finalize_group(
    scores: &[Vec<f32>],
    id2label: &HashMap<i64, String>,
    text: &str,
    start: usize,
    end: usize,
    num_classes: usize,
) -> Entity {
    // Average scores across subword tokens
    let mut avg = vec![0.0f32; num_classes];
    for row in scores {
        for (i, &val) in row.iter().enumerate() {
            avg[i] += val;
        }
    }
    let n = scores.len() as f32;
    for v in &mut avg {
        *v /= n;
    }

    let best_id = avg
        .iter()
        .enumerate()
        .max_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap())
        .map(|(i, _)| i)
        .unwrap_or(0);

    let label = id2label
        .get(&(best_id as i64))
        .cloned()
        .unwrap_or_else(|| format!("{best_id}"));

    let word = text.get(start..end).unwrap_or("").to_string();

    Entity {
        label,
        score: avg[best_id],
        word,
        start,
        end,
    }
}
