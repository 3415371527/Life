//! AdaBoost：教科书级复刻（Freund & Schapire 1995 集成学习）。
//!
//! 弱分类器（决策桩）串行训练：每轮选加权误差最小的桩，权重 α = ½·ln((1−ε)/ε)，
//! 加大被误分类样本的权重，最终加权多数投票 `H(x) = sign(Σ α_t·h_t(x))`。

/// 决策桩：单特征阈值 + 极性。
#[derive(Debug, Clone, Copy, PartialEq)]
struct Stump {
    feature: usize,
    threshold: f64,
    polarity: f64, // +1 或 -1
}

/// AdaBoost 集成分类器。
#[derive(Debug, Clone)]
pub struct AdaBoost {
    stumps: Vec<(Stump, f64)>, // (桩, α)。
}

impl AdaBoost {
    /// 训练（标签 ∈ {−1, +1}）。
    pub fn fit(data: &[([f64; 2], f64)], iterations: usize, seed: u64) -> Self {
        let _ = seed; // 保留签名，当前决策桩搜索是确定性的。
        let n = data.len();
        let mut weights = vec![1.0 / n as f64; n];
        let mut stumps = Vec::new();

        for _ in 0..iterations {
            // 选加权误差最小的决策桩。
            let stump = best_stump(data, &weights);
            let err = weighted_error(&stump, data, &weights);
            if err >= 0.5 {
                break; // 不比随机好，停止。
            }
            let alpha = if err <= 1e-12 {
                10.0 // 完美分类，给大权重。
            } else {
                0.5 * ((1.0 - err) / err).ln()
            };
            // 更新权重。
            for i in 0..n {
                let pred = stump_predict(&stump, &data[i].0);
                weights[i] *= (-alpha * data[i].1 * pred).exp();
            }
            let sum: f64 = weights.iter().sum();
            for w in &mut weights {
                *w /= sum;
            }
            stumps.push((stump, alpha));
            if err <= 1e-12 {
                break; // 已完美分类。
            }
        }
        AdaBoost { stumps }
    }

    /// 预测标签（±1）。
    pub fn predict(&self, x: &[f64; 2]) -> f64 {
        let sum: f64 = self
            .stumps
            .iter()
            .map(|(s, a)| a * stump_predict(s, x))
            .sum();
        if sum >= 0.0 {
            1.0
        } else {
            -1.0
        }
    }

    /// 弱分类器数量。
    pub fn n_stumps(&self) -> usize {
        self.stumps.len()
    }
}

fn stump_predict(s: &Stump, x: &[f64; 2]) -> f64 {
    if x[s.feature] < s.threshold {
        s.polarity
    } else {
        -s.polarity
    }
}

fn weighted_error(stump: &Stump, data: &[([f64; 2], f64)], weights: &[f64]) -> f64 {
    data.iter()
        .zip(weights)
        .filter(|((x, y), _)| stump_predict(stump, x) != *y)
        .map(|(_, w)| *w)
        .sum()
}

/// 搜索加权误差最小的决策桩（每个特征的中值阈值 × 两种极性）。
fn best_stump(data: &[([f64; 2], f64)], weights: &[f64]) -> Stump {
    let mut best = Stump { feature: 0, threshold: 0.0, polarity: 1.0 };
    let mut best_err = f64::INFINITY;
    for feature in 0..2 {
        let mut values: Vec<f64> = data.iter().map(|(x, _)| x[feature]).collect();
        values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        for i in 0..values.len() - 1 {
            let threshold = (values[i] + values[i + 1]) / 2.0;
            for &polarity in &[1.0, -1.0] {
                let stump = Stump { feature, threshold, polarity };
                let err = weighted_error(&stump, data, weights);
                if err < best_err {
                    best_err = err;
                    best = stump;
                }
            }
        }
    }
    best
}

/// 准确率。
pub fn accuracy(model: &AdaBoost, data: &[([f64; 2], f64)]) -> f64 {
    let correct = data.iter().filter(|(x, y)| model.predict(x) == *y).count();
    correct as f64 / data.len() as f64
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::{Rng, SeedableRng};

    /// 两个高斯簇，AdaBoost 集成准确率 > 90%。
    #[test]
    fn adaboost_classifies_two_clusters() {
        let mut rng = StdRng::seed_from_u64(42);
        let mut data = Vec::new();
        for _ in 0..100 {
            let x = [rng.gen_range(-1.0..1.0), rng.gen_range(-1.0..1.0)];
            data.push((x, -1.0));
        }
        for _ in 0..100 {
            let x = [rng.gen_range(4.0..6.0), rng.gen_range(4.0..6.0)];
            data.push((x, 1.0));
        }
        let model = AdaBoost::fit(&data, 20, 7);
        let acc = accuracy(&model, &data);
        assert!(acc > 0.9, "AdaBoost 应分类两簇，准确率 {}", acc);
        assert!(model.n_stumps() >= 1, "应至少集成一个弱分类器");
    }
}
