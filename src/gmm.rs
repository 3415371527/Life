//! EM 算法 / 高斯混合模型（GMM）：教科书级复刻（Dempster 1977）。
//!
//! 两个高斯分量混合，EM 迭代：
//! - **E 步**：计算责任 γ_ik（点 i 属于分量 k 的后验概率）。
//! - **M 步**：用责任加权更新混合权重 π、均值 μ、方差 σ²。

/// 一维双分量高斯混合模型。
#[derive(Debug, Clone, PartialEq)]
pub struct Gmm {
    weights: [f64; 2],
    means: [f64; 2],
    variances: [f64; 2],
}

impl Gmm {
    /// EM 拟合：随机初始化 + E/M 迭代。
    pub fn fit(points: &[f64], seed: u64, iterations: usize) -> Self {
        use rand::rngs::StdRng;
        use rand::{Rng, SeedableRng};
        let mut rng = StdRng::seed_from_u64(seed);
        // 随机初始化：从数据范围随机取两个均值。
        let lo = points.iter().cloned().fold(f64::INFINITY, f64::min);
        let hi = points.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let mut gmm = Gmm {
            weights: [0.5, 0.5],
            means: [rng.gen_range(lo..=hi), rng.gen_range(lo..=hi)],
            variances: [1.0, 1.0],
        };
        for _ in 0..iterations {
            // E 步：责任。
            let gamma: Vec<[f64; 2]> = points.iter().map(|&x| gmm.responsibilities(x)).collect();
            // M 步：更新参数。
            for k in 0..2 {
                let nk: f64 = gamma.iter().map(|g| g[k]).sum();
                let mu: f64 = points.iter().zip(&gamma).map(|(&x, g)| g[k] * x).sum::<f64>() / nk;
                let var: f64 = points
                    .iter()
                    .zip(&gamma)
                    .map(|(&x, g)| g[k] * (x - mu).powi(2))
                    .sum::<f64>()
                    / nk;
                gmm.means[k] = mu;
                gmm.variances[k] = var.max(1e-6);
                gmm.weights[k] = nk / points.len() as f64;
            }
        }
        gmm
    }

    /// 责任：P(分量 k | x)。
    pub fn responsibilities(&self, x: f64) -> [f64; 2] {
        let p0 = self.weights[0] * gaussian(x, self.means[0], self.variances[0]);
        let p1 = self.weights[1] * gaussian(x, self.means[1], self.variances[1]);
        let sum = p0 + p1;
        if sum == 0.0 {
            [0.5, 0.5]
        } else {
            [p0 / sum, p1 / sum]
        }
    }

    /// 两个分量的均值。
    pub fn means(&self) -> [f64; 2] {
        self.means
    }
}

fn gaussian(x: f64, mean: f64, var: f64) -> f64 {
    (-(x - mean).powi(2) / (2.0 * var)).exp() / (2.0 * std::f64::consts::PI * var).sqrt()
}

/// 生成两个高斯混合数据。
pub fn two_gaussians(n_each: usize, m1: f64, m2: f64, spread: f64, seed: u64) -> Vec<f64> {
    use rand::rngs::StdRng;
    use rand::{Rng, SeedableRng};
    let mut rng = StdRng::seed_from_u64(seed);
    let mut pts = Vec::new();
    for &m in &[m1, m2] {
        for _ in 0..n_each {
            let u1: f64 = rng.gen_range(1e-9..1.0);
            let u2: f64 = rng.gen_range(0.0..1.0);
            let z = (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos();
            pts.push(m + z * spread);
        }
    }
    pts
}

#[cfg(test)]
mod tests {
    use super::*;

    /// EM 恢复两个分量的均值（接近真实 m1=0, m2=5）。
    #[test]
    fn gmm_recovers_component_means() {
        let pts = two_gaussians(200, 0.0, 5.0, 0.5, 42);
        let gmm = Gmm::fit(&pts, 7, 200);
        let mut means = gmm.means();
        means.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        assert!(
            (means[0] - 0.0).abs() < 0.5,
            "分量 1 均值应≈0，实际 {}",
            means[0]
        );
        assert!(
            (means[1] - 5.0).abs() < 0.5,
            "分量 2 均值应≈5，实际 {}",
            means[1]
        );
    }

    /// 责任归一化：每个点的两分量责任之和 = 1。
    #[test]
    fn responsibilities_sum_to_one() {
        let pts = two_gaussians(50, 0.0, 4.0, 1.0, 1);
        let gmm = Gmm::fit(&pts, 2, 100);
        for &x in &pts {
            let g = gmm.responsibilities(x);
            assert!((g[0] + g[1] - 1.0).abs() < 1e-9, "责任应归一化");
        }
    }
}
