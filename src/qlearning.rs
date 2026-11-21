//! Q-learning（表格版时序差分强化学习）。
//!
//! 教科书级复刻（Sutton & Barto《Reinforcement Learning》）：organism 通过试错学习
//! 状态-动作价值 Q(s,a)，更新规则 `Q(s,a) ← Q(s,a) + α[r + γ·max_a' Q(s',a') − Q(s,a)]`。
//! 这是"会学习"的核心算法——不依赖模型，从奖励反馈中学出最优策略。

use std::collections::HashMap;

/// 一维格子世界的动作。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Move {
    Left,
    Right,
}

/// Q-learning（表格版）。
#[derive(Debug, Clone, PartialEq)]
pub struct QLearning {
    q: HashMap<(usize, Move), f64>,
    alpha: f64,
    gamma: f64,
}

impl QLearning {
    pub fn new(alpha: f64, gamma: f64) -> Self {
        Self {
            q: HashMap::new(),
            alpha,
            gamma,
        }
    }

    pub fn q_value(&self, s: usize, a: Move) -> f64 {
        *self.q.get(&(s, a)).unwrap_or(&0.0)
    }

    /// 贪心策略：argmax_a Q(s,a)。平局偏向 Right。
    pub fn best_action(&self, s: usize) -> Move {
        let left = self.q_value(s, Move::Left);
        let right = self.q_value(s, Move::Right);
        if right >= left {
            Move::Right
        } else {
            Move::Left
        }
    }

    /// Q 更新一步。
    pub fn update(&mut self, s: usize, a: Move, reward: f64, s_next: usize) {
        let max_next = self
            .q_value(s_next, Move::Left)
            .max(self.q_value(s_next, Move::Right));
        let old = self.q_value(s, a);
        let new = old + self.alpha * (reward + self.gamma * max_next - old);
        self.q.insert((s, a), new);
    }

    /// SARSA 更新（on-policy 时序差分）：`Q(s,a) += α[r + γ·Q(s',a') − Q(s,a)]`，
    /// 用**实际采取**的下一步动作 a'（而非贪心 max），与 Q-learning（off-policy）相对。
    pub fn sarsa_update(&mut self, s: usize, a: Move, reward: f64, s_next: usize, a_next: Move) {
        let q_next = self.q_value(s_next, a_next);
        let old = self.q_value(s, a);
        let new = old + self.alpha * (reward + self.gamma * q_next - old);
        self.q.insert((s, a), new);
    }
}

/// ε-greedy 探索：以 ε 概率随机动作，否则贪心。
pub fn epsilon_greedy(q: &QLearning, s: usize, epsilon: f64, rng: &mut impl rand::Rng) -> Move {
    if rng.gen_range(0.0..1.0) < epsilon {
        if rng.gen_bool(0.5) {
            Move::Left
        } else {
            Move::Right
        }
    } else {
        q.best_action(s)
    }
}

/// 一维格子世界转移：左/右移动，边界 clamp。返回新位置。
pub fn step(s: usize, a: Move, max_pos: usize) -> usize {
    match a {
        Move::Left => s.saturating_sub(1),
        Move::Right => (s + 1).min(max_pos),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    /// Q-learning 学会最优策略：从起点出发，贪心策略一路向右到达目标。
    #[test]
    fn qlearning_finds_optimal_policy() {
        let mut ql = QLearning::new(0.1, 0.9);
        let mut rng = StdRng::seed_from_u64(42);
        let goal = 5;

        // 训练：ε-greedy 探索 + Q 更新，跑 2000 episode。
        for _ in 0..2000 {
            let mut s = 0;
            for _ in 0..20 {
                let a = epsilon_greedy(&ql, s, 0.1, &mut rng);
                let s_next = step(s, a, goal);
                let r = if s_next == goal { 1.0 } else { 0.0 };
                ql.update(s, a, r, s_next);
                s = s_next;
                if s == goal {
                    break;
                }
            }
        }

        // 学习后：从任意非目标位置，贪心策略都应向右（走向目标）。
        assert_eq!(ql.best_action(0), Move::Right);
        assert_eq!(ql.best_action(2), Move::Right);
        assert_eq!(ql.best_action(4), Move::Right);
    }

    /// Q 值收敛：目标状态的 Q 值高于非目标。
    #[test]
    fn qlearning_converges_q_values() {
        let mut ql = QLearning::new(0.1, 0.9);
        let mut rng = StdRng::seed_from_u64(7);
        let goal = 3;

        for _ in 0..3000 {
            let mut s = 0;
            for _ in 0..15 {
                let a = epsilon_greedy(&ql, s, 0.1, &mut rng);
                let s_next = step(s, a, goal);
                let r = if s_next == goal { 1.0 } else { 0.0 };
                ql.update(s, a, r, s_next);
                s = s_next;
                if s == goal {
                    break;
                }
            }
        }

        // 离目标越近的"向右"动作价值越高（靠近奖励）。
        let q_right_near = ql.q_value(2, Move::Right);
        let q_right_far = ql.q_value(0, Move::Right);
        assert!(q_right_near > q_right_far, "近目标的 Q 值应更高");
    }

    /// SARSA（on-policy 时序差分）也学会最优策略。
    #[test]
    fn sarsa_finds_optimal_policy() {
        let mut ql = QLearning::new(0.1, 0.9);
        let mut rng = StdRng::seed_from_u64(42);
        let goal = 5;

        for _ in 0..2000 {
            let mut s = 0;
            let mut a = epsilon_greedy(&ql, s, 0.1, &mut rng);
            for _ in 0..20 {
                let s_next = step(s, a, goal);
                let r = if s_next == goal { 1.0 } else { 0.0 };
                // on-policy：用实际采取的下一步动作。
                let a_next = epsilon_greedy(&ql, s_next, 0.1, &mut rng);
                ql.sarsa_update(s, a, r, s_next, a_next);
                s = s_next;
                a = a_next;
                if s == goal {
                    break;
                }
            }
        }

        assert_eq!(ql.best_action(0), Move::Right);
        assert_eq!(ql.best_action(3), Move::Right);
    }
}
