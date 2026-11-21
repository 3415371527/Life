//! 感知机（perceptron）：教科书级复刻（Rosenblatt 1958，最原始神经网络）。
//!
//! 模型：ŷ = sign(w·x + b)。误分类时更新 `w ← w + η·y·x`，`b ← b + η·y`（y ∈ {−1,+1}）。
//! 感知机收敛定理：数据线性可分时，有限步内收敛（100% 准确）。

/// 感知机（2 维特征，二分类，标签 ∈ {−1, +1}）。
#[derive(Debug, Clone, PartialEq)]
pub struct Perceptron {
    weights: Vec<f64>,
    bias: f64,
}

impl Perceptron {
    pub fn new(n_features: usize) -> Self {
        Self {
            weights: vec![0.0; n_features],
            bias: 0.0,
        }
    }

    /// 预测标签（+1 或 −1）。
    pub fn predict(&self, x: &[f64]) -> f64 {
        let z: f64 = self
            .weights
            .iter()
            .zip(x)
            .map(|(w, xi)| w * xi)
            .sum::<f64>()
            + self.bias;
        if z > 0.0 {
            1.0
        } else {
            -1.0
        }
    }

    /// 更新一步（若误分类则更新；返回是否误分类）。
    pub fn update(&mut self, x: &[f64], y: f64, lr: f64) -> bool {
        let pred = self.predict(x);
        if (pred - y).abs() < 1e-9 {
            return false; // 分类正确，不更新。
        }
        for (w, xi) in self.weights.iter_mut().zip(x) {
            *w += lr * y * xi;
        }
        self.bias += lr * y;
        true
    }
}

/// 训练：重复扫数据直到一轮无误分类（收敛）或达到 max_epochs。
/// 返回经历的误分类更新次数。
pub fn train(model: &mut Perceptron, data: &[([f64; 2], f64)], lr: f64, max_epochs: usize) -> usize {
    let mut updates = 0;
    for _ in 0..max_epochs {
        let mut mistakes = 0;
        for (x, y) in data {
            if model.update(x, *y, lr) {
                mistakes += 1;
                updates += 1;
            }
        }
        if mistakes == 0 {
            break; // 收敛。
        }
    }
    updates
}

/// 准确率。
pub fn accuracy(model: &Perceptron, data: &[([f64; 2], f64)]) -> f64 {
    let correct = data
        .iter()
        .filter(|(x, y)| (model.predict(x) - *y).abs() < 1e-9)
        .count();
    correct as f64 / data.len() as f64
}

/// 生成线性可分数据（真实边界 x0 + x1 > 0，标签 ±1）。
pub fn linear_separable(n: usize, seed: u64) -> Vec<([f64; 2], f64)> {
    use rand::rngs::StdRng;
    use rand::{Rng, SeedableRng};
    let mut rng = StdRng::seed_from_u64(seed);
    let mut data = Vec::new();
    for _ in 0..n {
        let x = [rng.gen_range(-5.0..5.0), rng.gen_range(-5.0..5.0)];
        let y = if x[0] + x[1] > 0.0 { 1.0 } else { -1.0 };
        data.push((x, y));
    }
    data
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 感知机收敛定理：线性可分数据，训练后 100% 准确。
    #[test]
    fn perceptron_converges_on_linearly_separable() {
        let data = linear_separable(100, 42);
        let mut model = Perceptron::new(2);
        let updates = train(&mut model, &data, 0.1, 1000);
        let acc = accuracy(&model, &data);
        assert_eq!(acc, 1.0, "感知机应 100% 分类线性可分数据（更新 {} 次）", updates);
    }

    /// 误分类驱动更新：误分类点触发权重更新，正确点不触发。
    #[test]
    fn perceptron_updates_only_on_mistakes() {
        let data = linear_separable(50, 7);
        let mut model = Perceptron::new(2);
        // 第一轮必有误分类（初始权重全 0，所有点都预测 -1）。
        let mut mistakes = 0;
        for (x, y) in &data {
            if model.update(x, *y, 0.1) {
                mistakes += 1;
            }
        }
        assert!(mistakes > 0, "初始应有多处误分类");
    }
}
