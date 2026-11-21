//! 高斯朴素贝叶斯（naive Bayes）：教科书级复刻（贝叶斯分类）。
//!
//! 假设：每个特征在每类下是高斯分布，特征之间条件独立。
//! 分类：P(y|x) ∝ P(y) · Π_i N(x_i | μ_{y,i}, σ²_{y,i})。

/// 高斯朴素贝叶斯（2 维特征，二分类）。
#[derive(Debug, Clone, PartialEq)]
pub struct GaussianNaiveBayes {
    priors: [f64; 2],
    means: [[f64; 2]; 2],
    variances: [[f64; 2]; 2],
}

impl GaussianNaiveBayes {
    /// 拟合：估计每类的先验 + 每个特征的均值/方差（最大似然）。
    pub fn fit(data: &[([f64; 2], bool)]) -> Self {
        let mut counts = [0usize; 2];
        let mut sums = [[0.0; 2]; 2];
        for (x, y) in data {
            let c = if *y { 1 } else { 0 };
            counts[c] += 1;
            for f in 0..2 {
                sums[c][f] += x[f];
            }
        }
        let n = data.len() as f64;
        let priors = [
            counts[0] as f64 / n,
            counts[1] as f64 / n,
        ];
        let mut means = [[0.0; 2]; 2];
        let mut variances = [[0.0; 2]; 2];
        for c in 0..2 {
            for f in 0..2 {
                means[c][f] = if counts[c] > 0 { sums[c][f] / counts[c] as f64 } else { 0.0 };
            }
        }
        // 方差。
        let mut sq_sums = [[0.0; 2]; 2];
        for (x, y) in data {
            let c = if *y { 1 } else { 0 };
            for f in 0..2 {
                sq_sums[c][f] += (x[f] - means[c][f]).powi(2);
            }
        }
        for c in 0..2 {
            for f in 0..2 {
                variances[c][f] = if counts[c] > 0 {
                    (sq_sums[c][f] / counts[c] as f64).max(1e-6)
                } else {
                    1.0
                };
            }
        }
        Self {
            priors,
            means,
            variances,
        }
    }

    /// 预测标签。
    pub fn predict(&self, x: &[f64; 2]) -> bool {
        self.log_posterior(x, true) > self.log_posterior(x, false)
    }

    /// 对数后验（忽略归一化常数）。
    fn log_posterior(&self, x: &[f64; 2], y: bool) -> f64 {
        let c = if y { 1 } else { 0 };
        let mut lp = self.priors[c].ln();
        for f in 0..2 {
            let v = self.variances[c][f];
            let m = self.means[c][f];
            lp += -0.5 * (2.0 * std::f64::consts::PI * v).ln() - (x[f] - m).powi(2) / (2.0 * v);
        }
        lp
    }
}

/// 准确率。
pub fn accuracy(model: &GaussianNaiveBayes, data: &[([f64; 2], bool)]) -> f64 {
    let correct = data.iter().filter(|(x, y)| model.predict(x) == *y).count();
    correct as f64 / data.len() as f64
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::{Rng, SeedableRng};

    /// 两个高斯簇，朴素贝叶斯（高斯假设恰好匹配）分类准确率 > 90%。
    #[test]
    fn naive_bayes_classifies_gaussian_clusters() {
        let mut rng = StdRng::seed_from_u64(42);
        let mut data = Vec::new();
        for _ in 0..100 {
            let x = [rng.gen_range(-1.0..1.0), rng.gen_range(-1.0..1.0)];
            data.push((x, false));
        }
        for _ in 0..100 {
            let x = [rng.gen_range(4.0..6.0), rng.gen_range(4.0..6.0)];
            data.push((x, true));
        }
        let model = GaussianNaiveBayes::fit(&data);
        let acc = accuracy(&model, &data);
        assert!(acc > 0.9, "朴素贝叶斯应分类高斯簇，准确率 {}", acc);
    }

    /// 先验正确：均衡数据的先验接近 0.5。
    #[test]
    fn naive_bayes_priors_are_balanced() {
        let mut rng = StdRng::seed_from_u64(1);
        let mut data = Vec::new();
        for i in 0..100 {
            let x = [rng.gen_range(-2.0..2.0), rng.gen_range(-2.0..2.0)];
            data.push((x, i % 2 == 0));
        }
        let model = GaussianNaiveBayes::fit(&data);
        assert!((model.priors[0] - 0.5).abs() < 0.1, "均衡数据先验应≈0.5");
    }
}
