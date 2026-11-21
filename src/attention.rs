//! 注意力机制（scaled dot-product attention）：教科书级复刻（Vaswani 2017 的核心）。
//!
//! `Attention(Q,K,V) = softmax(Q·Kᵀ / √d_k)·V`。query 与每个 key 算相似度，
//! softmax 归一化成权重，对 value 加权求和——"按相关性聚合"。

/// scaled dot-product attention（单头，向量维度 d）。
/// 返回：attention 权重（softmax）和输出向量。
pub fn scaled_dot_product_attention(q: &[f64], keys: &[Vec<f64>], values: &[Vec<f64>]) -> (Vec<f64>, Vec<f64>) {
    let d = q.len() as f64;
    let scale = 1.0 / d.sqrt();
    // 分数 = q·k / √d。
    let scores: Vec<f64> = keys
        .iter()
        .map(|k| q.iter().zip(k).map(|(a, b)| a * b).sum::<f64>() * scale)
        .collect();
    // softmax。
    let weights = softmax(&scores);
    // 输出 = Σ w_i · v_i。
    let mut out = vec![0.0; values[0].len()];
    for (w, v) in weights.iter().zip(values) {
        for (o, vi) in out.iter_mut().zip(v) {
            *o += w * vi;
        }
    }
    (weights, out)
}

fn softmax(xs: &[f64]) -> Vec<f64> {
    let max = xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let exps: Vec<f64> = xs.iter().map(|x| (x - max).exp()).collect();
    let sum: f64 = exps.iter().sum();
    exps.iter().map(|e| e / sum).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 权重归一化：softmax 权重和 = 1。
    #[test]
    fn attention_weights_sum_to_one() {
        let q = vec![1.0, 0.0, 0.0, 0.0];
        let keys = vec![
            vec![1.0, 0.0, 0.0, 0.0],
            vec![0.0, 1.0, 0.0, 0.0],
            vec![0.0, 0.0, 1.0, 0.0],
        ];
        let values = vec![vec![1.0], vec![2.0], vec![3.0]];
        let (weights, _) = scaled_dot_product_attention(&q, &keys, &values);
        let sum: f64 = weights.iter().sum();
        assert!((sum - 1.0).abs() < 1e-9, "权重和应=1，实际 {}", sum);
    }

    /// 注意力聚焦：query 与某个 key 相同 → 输出接近对应 value。
    #[test]
    fn attention_focuses_on_matching_key() {
        let q = vec![0.0, 1.0, 0.0, 0.0]; // 与 key1 相同。
        let keys = vec![
            vec![1.0, 0.0, 0.0, 0.0],
            vec![0.0, 1.0, 0.0, 0.0],
            vec![0.0, 0.0, 1.0, 0.0],
        ];
        let values = vec![vec![10.0], vec![20.0], vec![30.0]];
        let (weights, out) = scaled_dot_product_attention(&q, &keys, &values);
        // key1 权重最大。
        assert!(weights[1] > weights[0] && weights[1] > weights[2], "key1 权重应最大");
        // 输出接近 value1 = 20。
        assert!((out[0] - 20.0).abs() < 5.0, "输出应接近 20，实际 {}", out[0]);
    }
}
