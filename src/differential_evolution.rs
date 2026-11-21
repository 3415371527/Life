//! 差分进化（DE）：教科书级复刻（Storn & Price 1997）。
//!
//! 种群式优化：每个个体做**差分变异** `v = x_r1 + F·(x_r2 − x_r3)`，
//! 然后**二项交叉**（每维以 CR 概率取变异值），最后**选择**（保留更优）。

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

/// 差分进化（DE/rand/1/bin）：最小化多维函数 f。返回找到的最优点。
pub fn differential_evolution(
    f: impl Fn(&[f64]) -> f64,
    bounds: &[(f64, f64)],
    n_population: usize,
    iterations: usize,
    seed: u64,
) -> Vec<f64> {
    let dim = bounds.len();
    let mut rng = StdRng::seed_from_u64(seed);
    let f_weight = 0.8;
    let cr = 0.9;

    // 初始化种群。
    let mut pop: Vec<Vec<f64>> = (0..n_population)
        .map(|_| {
            bounds
                .iter()
                .map(|(lo, hi)| rng.gen_range(*lo..=*hi))
                .collect()
        })
        .collect();
    let mut fitness: Vec<f64> = pop.iter().map(|x| f(x)).collect();

    for _ in 0..iterations {
        for i in 0..n_population {
            // 选三个互不相同且 ≠ i 的个体。
            let (r1, r2, r3) = pick_three(&mut rng, n_population, i);
            // 变异 + 交叉 + 选择。
            let mut candidate = pop[i].clone();
            let mut changed = false;
            for d in 0..dim {
                if rng.gen_range(0.0..1.0) < cr {
                    let v = pop[r1][d] + f_weight * (pop[r2][d] - pop[r3][d]);
                    candidate[d] = v.clamp(bounds[d].0, bounds[d].1);
                    changed = true;
                }
            }
            if changed {
                let cand_fit = f(&candidate);
                if cand_fit < fitness[i] {
                    pop[i] = candidate;
                    fitness[i] = cand_fit;
                }
            }
        }
    }

    // 返回最优个体。
    let best_idx = fitness
        .iter()
        .enumerate()
        .min_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(i, _)| i)
        .unwrap();
    pop[best_idx].clone()
}

/// 选三个互不相同且 ≠ i 的下标。
fn pick_three(rng: &mut impl Rng, n: usize, exclude: usize) -> (usize, usize, usize) {
    let mut a = rng.gen_range(0..n - 1);
    if a >= exclude {
        a += 1;
    }
    let mut b = rng.gen_range(0..n - 2);
    let mut c = rng.gen_range(0..n - 3);
    // 简单去重（近似，够用）。
    while b == exclude || b == a {
        b = rng.gen_range(0..n);
    }
    while c == exclude || c == a || c == b {
        c = rng.gen_range(0..n);
    }
    (a, b, c)
}

/// 二维 Rastrigin（与 pso 一致）。
pub fn rastrigin_2d(x: &[f64]) -> f64 {
    x[0] * x[0] + x[1] * x[1]
        - 10.0 * (2.0 * std::f64::consts::PI * x[0]).cos()
        - 10.0 * (2.0 * std::f64::consts::PI * x[1]).cos()
        + 20.0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// DE 找到二维 Rastrigin 全局最小（f≈0）。
    #[test]
    fn de_finds_global_minimum() {
        let result = differential_evolution(
            rastrigin_2d,
            &[(-5.12, 5.12), (-5.12, 5.12)],
            40,
            300,
            42,
        );
        let val = rastrigin_2d(&result);
        assert!(
            val < 1.0,
            "DE 应找到全局最小（f≈0），实际位置 {:?} 值 {}",
            result,
            val
        );
    }

    /// DE 找到的解优于随机初始化。
    #[test]
    fn de_beats_random() {
        let result = differential_evolution(
            rastrigin_2d,
            &[(-5.12, 5.12), (-5.12, 5.12)],
            30,
            200,
            7,
        );
        assert!(rastrigin_2d(&result) < 5.0, "DE 应显著优于随机");
    }
}
