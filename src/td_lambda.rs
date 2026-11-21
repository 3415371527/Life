//! TD(λ) 资格迹：教科书级复刻（Sutton & Barto 第 12 章）。
//!
//! 价值预测的资格迹版本：`δ = r + γ·V(s') − V(s)`，`e(s) += 1`，
//! `V += α·δ·e`，`e *= γλ`。λ 从 0（TD(0)）到 1（等价 MC）平滑过渡。
//! 经典例 7.1：5 状态随机游走，真实价值 [1/6, 2/6, 3/6, 4/6, 5/6]。

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

/// TD(λ) 价值预测（随机游走：状态 1..=5，左端终止奖励 0，右端终止奖励 1）。
/// 返回 5 个状态的价值估计。
pub fn td_lambda(
    n_states: usize,
    alpha: f64,
    lambda: f64,
    gamma: f64,
    episodes: usize,
    seed: u64,
) -> Vec<f64> {
    let mut rng = StdRng::seed_from_u64(seed);
    let mut v = vec![0.5; n_states];
    for _ in 0..episodes {
        let mut e = vec![0.0; n_states];
        let mut s = n_states / 2; // 从中间开始。
        loop {
            // 随机左右走。
            let s_next = if rng.gen_bool(0.5) { s + 1 } else { s - 1 };
            // 右端（n_states+1）终止奖励 1；左端（0）终止奖励 0。
            let reward = if s_next == n_states + 1 { 1.0 } else { 0.0 };
            let terminal = s_next == 0 || s_next == n_states + 1;
            let v_next = if terminal { 0.0 } else { v[s_next - 1] };
            let delta = reward + gamma * v_next - v[s - 1];
            e[s - 1] += 1.0;
            for i in 0..n_states {
                v[i] += alpha * delta * e[i];
                e[i] *= gamma * lambda;
            }
            if terminal {
                break;
            }
            s = s_next;
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    /// TD(λ) 收敛到真实价值 [1/6, 2/6, 3/6, 4/6, 5/6]。
    #[test]
    fn td_lambda_converges_to_true_values() {
        let v = td_lambda(5, 0.05, 0.5, 1.0, 5000, 42);
        let truth = [1.0 / 6.0, 2.0 / 6.0, 3.0 / 6.0, 4.0 / 6.0, 5.0 / 6.0];
        for i in 0..5 {
            assert!(
                (v[i] - truth[i]).abs() < 0.05,
                "状态 {} 应≈{}，实际 {}",
                i + 1,
                truth[i],
                v[i]
            );
        }
    }

    /// 价值单调递增（越靠近右端奖励越高）。
    #[test]
    fn td_lambda_values_increase_toward_reward() {
        let v = td_lambda(5, 0.05, 0.9, 1.0, 3000, 7);
        for i in 0..4 {
            assert!(v[i] < v[i + 1], "价值应向右端递增：{} < {}", v[i], v[i + 1]);
        }
    }
}
