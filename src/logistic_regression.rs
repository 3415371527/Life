//! 逻辑回归：教科书级复刻（二分类，sigmoid + 梯度下降最小化交叉熵）。
//!
//! 模型：p(y=1|x) = σ(w·x + b)，σ 是 sigmoid。损失 = 交叉熵，
//! 梯度 dL/dw = (p − y)·x，梯度下降更新。

/// 逻辑回归分类器（2 维特征）。
#[derive(Debug, Clone, PartialEq)]
pub struct LogisticRegression {
    weights: Vec<f64>,
    bias: f64,
}

impl LogisticRegression {
    pub fn new(n_features: usize) -> Self {
        Self {
            weights: vec![0.0; n_features],
            bias: 0.0,
        }
    }

    /// 预测概率 p(y=1|x)。
    pub fn predict_prob(&self, x: &[f64]) -> f64 {
        let z: f64 = self
            .weights
            .iter()
            .zip(x)
            .map(|(w, xi)| w * xi)
            .sum::<f64>()
            + self.bias;
        sigmoid(z)
    }

    /// 二分类预测。
    pub fn predict(&self, x: &[f64]) -> bool {
        self.predict_prob(x) > 0.5
    }

    /// 梯度下降一步（交叉熵损失）。
    pub fn train_step(&mut self, x: &[f64], y: bool, lr: f64) {
        let p = self.predict_prob(x);
        let target = if y { 1.0 } else { 0.0 };
        let err = p - target; // dL/dz
        for (w, xi) in self.weights.iter_mut().zip(x) {
            *w -= lr * err * xi;
        }
        self.bias -= lr * err;
    }
}

/// sigmoid。
fn sigmoid(z: f64) -> f64 {
    1.0 / (1.0 + (-z).exp())
}

/// 训练循环：对每个样本做一步梯度下降，重复 epochs 轮。
pub fn train(model: &mut LogisticRegression, data: &[([f64; 2], bool)], lr: f64, epochs: usize) {
    for _ in 0..epochs {
        for (x, y) in data {
            model.train_step(x, *y, lr);
        }
    }
}

/// 准确率。
pub fn accuracy(model: &LogisticRegression, data: &[([f64; 2], bool)]) -> f64 {
    let correct = data
        .iter()
        .filter(|(x, y)| model.predict(x) == *y)
        .count();
    correct as f64 / data.len() as f64
}

/// 生成线性可分数据：真实边界 x0 + x1 > 0 为正例，加噪声。
pub fn linear_separable(n: usize, seed: u64) -> Vec<([f64; 2], bool)> {
    use rand::rngs::StdRng;
    use rand::{Rng, SeedableRng};
    let mut rng = StdRng::seed_from_u64(seed);
    let mut data = Vec::new();
    for _ in 0..n {
        let x = [rng.gen_range(-5.0..5.0), rng.gen_range(-5.0..5.0)];
        let y = x[0] + x[1] > 0.0;
        data.push((x, y));
    }
    data
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 线性可分数据，训练后准确率 > 90%。
    #[test]
    fn logistic_regression_classifies_linearly_separable() {
        let data = linear_separable(200, 42);
        let mut model = LogisticRegression::new(2);
        train(&mut model, &data, 0.05, 100);
        let acc = accuracy(&model, &data);
        assert!(acc > 0.9, "逻辑回归应分类线性可分数据，准确率 {}", acc);
    }

    /// 交叉熵损失随训练下降。
    #[test]
    fn logistic_regression_loss_decreases() {
        let data = linear_separable(100, 7);
        let mut model = LogisticRegression::new(2);
        let loss = |m: &LogisticRegression| -> f64 {
            data.iter()
                .map(|(x, y)| {
                    let p = m.predict_prob(x);
                    let t = if *y { 1.0 } else { 0.0 };
                    -(t * p.ln() + (1.0 - t) * (1.0 - p).ln())
                })
                .sum::<f64>()
                / data.len() as f64
        };
        let before = loss(&model);
        train(&mut model, &data, 0.05, 50);
        let after = loss(&model);
        assert!(after < before, "交叉熵应下降：{} -> {}", before, after);
    }
}
