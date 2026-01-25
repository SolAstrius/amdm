/// Numerically stable softmax over last axis of a 2D slice.
/// Input: logits of shape [seq_len, num_classes]
/// Output: probabilities of same shape.
pub fn softmax_2d(logits: &[f32], num_classes: usize) -> Vec<f32> {
    let seq_len = logits.len() / num_classes;
    let mut out = vec![0.0f32; logits.len()];
    for i in 0..seq_len {
        let row = &logits[i * num_classes..(i + 1) * num_classes];
        let max = row.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
        let mut sum = 0.0f32;
        for (j, &val) in row.iter().enumerate() {
            let e = (val - max).exp();
            out[i * num_classes + j] = e;
            sum += e;
        }
        for j in 0..num_classes {
            out[i * num_classes + j] /= sum;
        }
    }
    out
}

/// Softmax over a 1D slice (single row of logits).
pub fn softmax_1d(logits: &[f32]) -> Vec<f32> {
    let max = logits.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
    let exps: Vec<f32> = logits.iter().map(|&v| (v - max).exp()).collect();
    let sum: f32 = exps.iter().sum();
    exps.into_iter().map(|e| e / sum).collect()
}
