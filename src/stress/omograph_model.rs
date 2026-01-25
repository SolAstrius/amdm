use std::path::Path;

use ort::session::Session;
use ort::value::TensorRef;
use tokenizers::{PaddingParams, Tokenizer};

use super::softmax::softmax_1d;

/// NLI-style omograph disambiguation model.
/// Given a sentence and several stress hypotheses for an ambiguous word,
/// picks the hypothesis most consistent with context.
pub struct OmographModel {
    session: Session,
    tokenizer: Tokenizer,
}

impl std::fmt::Debug for OmographModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OmographModel").finish_non_exhaustive()
    }
}

impl OmographModel {
    pub fn load(model_dir: &Path) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let session = Session::builder()?
            .with_intra_threads(1)?
            .commit_from_file(model_dir.join("model.onnx"))?;

        let mut tokenizer = Tokenizer::from_file(model_dir.join("tokenizer.json"))
            .map_err(|e| format!("tokenizer load: {e}"))?;

        // Enable padding for batch inference
        tokenizer.with_padding(Some(PaddingParams::default()));

        Ok(Self { session, tokenizer })
    }

    /// Given a sentence context and a list of stress hypotheses (e.g. ["зам+ок", "замо+к"]),
    /// returns the index of the best hypothesis.
    pub fn classify(&mut self, sentence: &str, hypotheses: &[String]) -> usize {
        if hypotheses.len() <= 1 {
            return 0;
        }

        // Build (text, hypothesis) pairs for NLI classification.
        // The sentence is the premise, each hypothesis-inserted sentence is the hypothesis.
        let pairs: Vec<(String, String)> = hypotheses
            .iter()
            .map(|h| (sentence.to_string(), h.clone()))
            .collect();

        // Encode all pairs with padding
        let encodings: Vec<_> = pairs
            .iter()
            .filter_map(|(text, hyp)| {
                self.tokenizer
                    .encode((text.as_str(), hyp.as_str()), false)
                    .ok()
            })
            .collect();

        if encodings.is_empty() {
            return 0;
        }

        // Find max length for padding
        let max_len = encodings.iter().map(|e| e.len()).max().unwrap_or(0);
        let batch_size = encodings.len();

        // Flatten into batched tensors [batch_size, max_len]
        let mut ids = vec![0i64; batch_size * max_len];
        let mut mask = vec![0i64; batch_size * max_len];
        let mut type_ids = vec![0i64; batch_size * max_len];

        for (i, enc) in encodings.iter().enumerate() {
            for (j, &id) in enc.get_ids().iter().enumerate() {
                ids[i * max_len + j] = id as i64;
            }
            for (j, &m) in enc.get_attention_mask().iter().enumerate() {
                mask[i * max_len + j] = m as i64;
            }
            for (j, &t) in enc.get_type_ids().iter().enumerate() {
                type_ids[i * max_len + j] = t as i64;
            }
        }

        let Ok(input_ids) = TensorRef::from_array_view(([batch_size, max_len], ids.as_slice()))
        else {
            return 0;
        };
        let Ok(attention_mask) =
            TensorRef::from_array_view(([batch_size, max_len], mask.as_slice()))
        else {
            return 0;
        };
        let Ok(token_type_ids) =
            TensorRef::from_array_view(([batch_size, max_len], type_ids.as_slice()))
        else {
            return 0;
        };

        let outputs =
            match self
                .session
                .run(ort::inputs![input_ids, token_type_ids, attention_mask])
            {
                Ok(o) => o,
                Err(_) => return 0,
            };

        let (_dims, logits_flat) = match outputs[0].try_extract_tensor::<f32>() {
            Ok(v) => v,
            Err(_) => return 0,
        };

        // logits shape: [batch_size, 2] (contradiction vs entailment)
        // We want softmax(logits)[1] = entailment probability for each hypothesis
        let mut best_idx = 0;
        let mut best_score = f32::NEG_INFINITY;

        for i in 0..batch_size {
            let row = &logits_flat[i * 2..(i + 1) * 2];
            let probs = softmax_1d(row);
            let entailment_score = probs.get(1).copied().unwrap_or(0.0);
            if entailment_score > best_score {
                best_score = entailment_score;
                best_idx = i;
            }
        }

        best_idx
    }
}
