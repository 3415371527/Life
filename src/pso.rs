//! 粒子群优化（PSO）：教科书级复刻（Kennedy & Eberhart 1995）。
//!
//! 一群粒子在解空间飞行，每个粒子追踪个体最优（pbest）和全局最优（gbest），
//! 速度更新 `v ← w·v + c1·r1·(pbest−x) + c2·r2·(gbest−x)`，位置 `x ← x + v`。

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

/// 粒子群优化：最小化多维函数 f。返回找到的最优点。
pub fn pso(
    f: impl Fn(&[f64]) -> f64,
    bounds: &[(f64, f64)],
    n_particles: usize,
    iterations: usize,
    seed: u64,
) -> Vec<f64> {
    let dim = bounds.len();
    let mut rng = StdRng::seed_from_u64(seed);
    let w = 0.7; // 惯性权重。
    let c1 = 1.5;
    let c2 = 1.5;

    // 初始化粒子。
    let mut positions: Vec<Vec<f64>> = (0..n_particles)
        .map(|_| {
            bounds
                .iter()
                .map(|(lo, hi)| rng.gen_range(*lo..=*hi))
                .collect()
        })
        .collect();
    let mut velocities: Vec<Vec<f64>> = vec![vec![0.0; dim]; n_particles];
    let mut pbest: Vec<Vec<f64>> = positions.clone();
    let mut pbest_val: Vec<f64> = positions.iter().map(|x| f(x)).collect();
    // 全局最优。
    let gbest_idx = pbest_val
        .iter()
        .enumerate()
        .min_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(i, _)| i)
        .unwrap();
    let mut gbest = positions[gbest_idx].clone();

    for _ in 0..iterations {
        for i in 0..n_particles {
            for d in 0..dim {
                let r1: f64 = rng.gen_range(0.0..1.0);
                let r2: f64 = rng.gen_range(0.0..1.0);
                velocities[i][d] = w * velocities[i][d]
                    + c1 * r1 * (pbest[i][d] - positions[i][d])
                    + c2 * r2 * (gbest[d] - positions[i][d]);
                positions[i][d] = (positions[i][d] + velocities[i][d])
                    .clamp(bounds[d].0, bounds[d].1);
            }
            // 更新 pbest。
            let val = f(&positions[i]);
            if val < pbest_val[i] {
                pbest_val[i] = val;
                pbest[i] = positions[i].clone();
                if val < f(&gbest) {
                    gbest = positions[i].clone();
                }
            }
        }
    }
    gbest
}

/// 二维 Rastrigin：f(x,y) = x²+y² − 10(cos2πx + cos2πy) + 20，全局最小 (0,0)（f=0）。
pub fn rastrigin_2d(x: &[f64]) -> f64 {
    x[0] * x[0] + x[1] * x[1]
        - 10.0 * (2.0 * std::f64::consts::PI * x[0]).cos()
        - 10.0 * (2.0 * std::f64::consts::PI * x[1]).cos()
        + 20.0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// PSO 找到二维 Rastrigin 的全局最小（f≈0）。
    #[test]
    fn pso_finds_global_minimum() {
        let result = pso(rastrigin_2d, &[(-5.12, 5.12), (-5.12, 5.12)], 50, 200, 42);
        let val = rastrigin_2d(&result);
        assert!(
            val < 1.0,
            "PSO 应找到全局最小（f≈0），实际位置 {:?} 值 {}",
            result,
            val
        );
    }

    /// PSO 找到的解优于随机初始化（f 显著小于平均随机点）。
    #[test]
    fn pso_beats_random() {
        let result = pso(rastrigin_2d, &[(-5.12, 5.12), (-5.12, 5.12)], 30, 150, 7);
        // 随机点在 Rastrigin 上平均 f 约 20-30，PSO 应显著更低。
        assert!(rastrigin_2d(&result) < 5.0, "PSO 应显著优于随机");
    }
}
