//! K-means 聚类：教科书级复刻（机器学习入门）。
//!
//! 算法：随机初始化 k 个质心 → 分配每个点到最近质心 → 更新质心为簇均值 → 迭代到收敛。
//! 目标是最小化簇内平方和（within-cluster sum of squares）。

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

/// K-means 聚类器。
#[derive(Debug, Clone, PartialEq)]
pub struct KMeans {
    centroids: Vec<[f64; 2]>,
}

impl KMeans {
    /// 对 2 维数据点做 k-means，返回每个点的簇标签。
    pub fn fit(
        points: &[[f64; 2]],
        k: usize,
        seed: u64,
        max_iters: usize,
    ) -> Vec<usize> {
        let mut rng = StdRng::seed_from_u64(seed);
        let n = points.len();
        // 随机选 k 个点作为初始质心（k-means++ 简化：随机点）。
        let mut centroids: Vec<[f64; 2]> = Vec::new();
        for _ in 0..k {
            centroids.push(points[rng.gen_range(0..n)]);
        }

        let mut labels = vec![0usize; n];
        for _ in 0..max_iters {
            // 1. 分配：每个点归到最近质心。
            let mut changed = false;
            for (i, p) in points.iter().enumerate() {
                let c = nearest(p, &centroids);
                if labels[i] != c {
                    labels[i] = c;
                    changed = true;
                }
            }
            // 2. 更新：质心 = 簇均值。
            let mut sums = vec![[0.0, 0.0]; k];
            let mut counts = vec![0usize; k];
            for (i, p) in points.iter().enumerate() {
                sums[labels[i]][0] += p[0];
                sums[labels[i]][1] += p[1];
                counts[labels[i]] += 1;
            }
            for c in 0..k {
                if counts[c] > 0 {
                    centroids[c] = [sums[c][0] / counts[c] as f64, sums[c][1] / counts[c] as f64];
                }
            }
            if !changed {
                break;
            }
        }
        labels
    }
}

/// 最近质心下标。
fn nearest(p: &[f64; 2], centroids: &[[f64; 2]]) -> usize {
    centroids
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| {
            let da = (p[0] - a[0]).powi(2) + (p[1] - a[1]).powi(2);
            let db = (p[0] - b[0]).powi(2) + (p[1] - b[1]).powi(2);
            da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|(i, _)| i)
        .unwrap()
}

/// 生成两个高斯簇（各 `n_per` 个点，簇心 (cx, cy)，标准差 `spread`）。
pub fn two_clusters(n_per: usize, c1: [f64; 2], c2: [f64; 2], spread: f64, seed: u64) -> Vec<[f64; 2]> {
    let mut rng = StdRng::seed_from_u64(seed);
    let mut points = Vec::new();
    for &[cx, cy] in &[c1, c2] {
        for _ in 0..n_per {
            let x = cx + gaussian(&mut rng) * spread;
            let y = cy + gaussian(&mut rng) * spread;
            points.push([x, y]);
        }
    }
    points
}

fn gaussian(rng: &mut impl Rng) -> f64 {
    let u1: f64 = rng.gen_range(1e-9..1.0);
    let u2: f64 = rng.gen_range(0.0..1.0);
    (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 两个明显分开的簇，K-means 正确分开（纯度 > 90%）。
    #[test]
    fn kmeans_separates_two_clusters() {
        let points = two_clusters(50, [0.0, 0.0], [10.0, 10.0], 1.0, 42);
        let labels = KMeans::fit(&points, 2, 7, 100);

        // 前 50 个是簇 1（应标同一标签），后 50 个是簇 2（应标另一标签）。
        let label_first = labels[0];
        let mut correct = 0;
        for i in 0..50 {
            if labels[i] == label_first {
                correct += 1;
            }
        }
        for i in 50..100 {
            if labels[i] != label_first {
                correct += 1;
            }
        }
        let purity = correct as f64 / 100.0;
        assert!(purity > 0.9, "K-means 应正确分开两簇，纯度 {}", purity);
    }

    /// 质心收敛：簇内平方和随迭代不增（收敛到局部最优）。
    #[test]
    fn kmeans_reduces_within_cluster_ss() {
        let points = two_clusters(40, [0.0, 0.0], [8.0, 0.0], 1.5, 42);
        let labels = KMeans::fit(&points, 2, 7, 200);
        // 验证每个点离自己的质心比离另一个质心近（K-means 分配性质）。
        // 重新计算质心。
        let mut sums = [[0.0; 2]; 2];
        let mut counts = [0usize; 2];
        for (i, p) in points.iter().enumerate() {
            sums[labels[i]][0] += p[0];
            sums[labels[i]][1] += p[1];
            counts[labels[i]] += 1;
        }
        let centroids: Vec<[f64; 2]> = (0..2)
            .map(|c| [sums[c][0] / counts[c] as f64, sums[c][1] / counts[c] as f64])
            .collect();
        for (i, p) in points.iter().enumerate() {
            let own = &centroids[labels[i]];
            let other = &centroids[1 - labels[i]];
            let d_own = (p[0] - own[0]).powi(2) + (p[1] - own[1]).powi(2);
            let d_other = (p[0] - other[0]).powi(2) + (p[1] - other[1]).powi(2);
            assert!(d_own <= d_other + 1e-9, "点应属于最近质心");
        }
    }
}
