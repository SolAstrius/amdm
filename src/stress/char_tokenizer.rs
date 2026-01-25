use std::collections::HashMap;
use std::path::Path;

/// Character-level tokenizer matching RUAccent's CharTokenizer.
/// Vocab format: one token per line in vocab.txt.
/// Special tokens: `[pad]`=0, `[unk]`=1, `[bos]`=2, `[eos]`=3 (by convention).
#[derive(Debug)]
pub struct CharTokenizer {
    token_to_id: HashMap<String, i64>,
    bos_id: i64,
    eos_id: i64,
    unk_id: i64,
}

pub struct CharTokenizerOutput {
    pub input_ids: Vec<i64>,
    pub token_type_ids: Vec<i64>,
    pub attention_mask: Vec<i64>,
}

impl CharTokenizer {
    pub fn from_vocab_file(path: &Path) -> std::io::Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let mut token_to_id = HashMap::new();
        for (idx, line) in content.lines().enumerate() {
            token_to_id.insert(line.to_string(), idx as i64);
        }

        let bos_id = token_to_id.get("[bos]").copied().unwrap_or(2);
        let eos_id = token_to_id.get("[eos]").copied().unwrap_or(3);
        let unk_id = token_to_id.get("[unk]").copied().unwrap_or(1);

        Ok(Self {
            token_to_id,
            bos_id,
            eos_id,
            unk_id,
        })
    }

    /// Tokenize a word into character IDs with `[bos]` and `[eos]`.
    pub fn encode(&self, text: &str) -> CharTokenizerOutput {
        let lower = text.to_lowercase();
        let mut ids = Vec::with_capacity(lower.chars().count() + 2);
        ids.push(self.bos_id);
        for ch in lower.chars() {
            let s = ch.to_string();
            let id = self.token_to_id.get(&s).copied().unwrap_or(self.unk_id);
            ids.push(id);
        }
        ids.push(self.eos_id);

        let len = ids.len();
        CharTokenizerOutput {
            input_ids: ids,
            token_type_ids: vec![0i64; len],
            attention_mask: vec![1i64; len],
        }
    }
}
