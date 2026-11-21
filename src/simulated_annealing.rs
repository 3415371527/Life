//! 模拟退火（simulated annealing）：教科书级复刻（Kirkpatrick 1983 全局优化）。
//!
//! 思想：允许以概率 `exp(−ΔE/T)` 接受更差的解（Metropolis 准则），温度 T 逐步下降，
//! 从而跳出局部极小、逼近全局最优。对照爬山（总接受更优）会卡在局部极小。

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

/// 模拟退火：最小化一维函数 f。返回找到的最优点。
pub fn simulated_annealing(
    f: impl Fn(f64) -> f64,
    start: f64,
    t0: f64,
    cooling: f64,
    steps: usize,
    seed: u64,
) -> f64 {
    let mut rng = StdRng::seed_from_u64(seed);
    let mut x = start;
    let mut e = f(x);
    let mut best_x = x;
    let mut best_e = e;
    let mut t = t0;
    for _ in 0..steps {
        // 邻域扰动。
        let x_new = x + rng.gen_range(-1.0..=1.0);
        let e_new = f(x_new);
        // Metropolis 准则：更优必接受，更差以 exp(-ΔE/T) 概率接受。
        if e_new < e || rng.gen_range(0.0..1.0) < (-(e_new - e) / t).exp() {
            x = x_new;
            e = e_new;
        }
        if e < best_e {
            best_e = e;
            best_x = x;
        }
        t *= cooling;
    }
    best_x
}

/// 爬山：总是接受更优解（对照——会卡在局部极小）。
pub fn hill_climb(
    f: impl Fn(f64) -> f64,
    start: f64,
    step_size: f64,
    steps: usize,
    seed: u64,
) -> f64 {
    let mut rng = StdRng::seed_from_u64(seed);
    let mut x = start;
    let mut e = f(x);
    for _ in 0..steps {
        let x_new = x + rng.gen_range(-step_size..=step_size);
        let e_new = f(x_new);
        if e_new < e {
            x = x_new;
            e = e_new;
        }
    }
    x
}

/// 一维 Rastrigin：f(x) = x² − 10·cos(2πx) + 10，全局最小 x=0（f=0），x=±1,±2… 是局部极小。
pub fn rastrigin(x: f64) -> f64 {
    x * x - 10.0 * (2.0 * std::f64::consts::PI * x).cos() + 10.0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 模拟退火从局部极小附近（x=3）跳到全局最小（x≈0）。
    #[test]
    fn annealing_finds_global_minimum() {
        let result = simulated_annealing(rastrigin, 3.0, 10.0, 0.95, 5000, 42);
        assert!(
            result.abs() < 0.5,
            "退火应找到全局最小 x≈0，实际 {}",
            result
        );
        assert!(
            rastrigin(result) < 1.0,
            "退火应找到接近 0 的目标值，实际 {}",
            rastrigin(result)
        );
    }

    /// 爬山从 x=3 卡在局部极小（x≈3，f=9），找不到全局 x=0。
    #[test]
    fn hill_climbing_gets_stuck() {
        let result = hill_climb(rastrigin, 3.0, 0.2, 2000, 42);
        assert!(
            result > 2.0,
            "爬山应卡在局部极小 x≈3，实际 {}",
            result
        );
    }
}
