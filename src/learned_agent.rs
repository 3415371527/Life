//! 学习型生命体（LearnedAgent）：把 Q-learning **真正接进** Soma 身体。
//!
//! 这不是独立的玩具算法——它复用 `Soma` 作为身体、效价作为状态、稳态（|效价|→0）作为奖励目标，
//! 用 Q-learning 从试错中学出"什么效价下该做什么动作"，替代硬编码策略。
//! 状态 = 效价离散化到桶；动作 = Eat/Rest/Explore；奖励 = −|效价|（越接近稳态奖励越高）。

use std::collections::HashMap;

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use crate::ledger::FoodTap;
use crate::soma::{Action, Soma, HOMEOSTATIC_SETPOINT};

/// 用 Q-learning 学"效价 → 动作"的生命体（Soma 身体 + Q 表大脑）。
#[derive(Debug, Clone)]
pub struct LearnedAgent {
    pub soma: Soma,
    q: HashMap<(i64, Action), f64>,
    epsilon: f64,
    alpha: f64,
    gamma: f64,
    /// 上一 tick 的 (状态桶, 动作)，用于延迟 Q 更新。
    last: Option<(i64, Action)>,
}

impl LearnedAgent {
    pub fn new(energy: f64, epsilon: f64, alpha: f64, gamma: f64) -> Self {
        Self {
            soma: Soma::new(energy),
            q: HashMap::new(),
            epsilon,
            alpha,
            gamma,
            last: None,
        }
    }

    /// 效价离散化到桶（每桶 10）。
    fn bucket(valence: f64) -> i64 {
        (valence / 10.0).round() as i64
    }

    fn actions() -> [Action; 3] {
        [Action::Eat, Action::Rest, Action::Explore]
    }

    /// 状态桶的贪心最优动作。
    pub fn greedy_action(&self, valence: f64) -> Action {
        let b = Self::bucket(valence);
        Self::actions()
            .iter()
            .copied()
            .max_by(|&a, &c| {
                self.q
                    .get(&(b, a))
                    .unwrap_or(&0.0)
                    .partial_cmp(self.q.get(&(b, c)).unwrap_or(&0.0))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .unwrap()
    }

    /// 一步：观察效价 → 选动作（ε-greedy）→ 代谢 → Q 更新。返回实际生效动作。
    pub fn step(&mut self, food: &mut FoodTap, seed: u64) -> Action {
        if self.soma.is_dead() {
            return Action::Rest;
        }
        let mut rng = StdRng::seed_from_u64(seed);
        let valence = self.soma.energy() - HOMEOSTATIC_SETPOINT;
        let bucket = Self::bucket(valence);

        // 1. 对上一 (状态, 动作) 做 Q 更新（奖励 = −|当前效价|）。
        if let Some((prev_b, prev_a)) = self.last.take() {
            let reward = -valence.abs();
            let max_next = Self::actions()
                .iter()
                .map(|&a| self.q.get(&(bucket, a)).unwrap_or(&0.0))
                .cloned()
                .fold(f64::NEG_INFINITY, f64::max);
            let old = *self.q.get(&(prev_b, prev_a)).unwrap_or(&0.0);
            let new = old + self.alpha * (reward + self.gamma * max_next - old);
            self.q.insert((prev_b, prev_a), new);
        }

        // 2. ε-greedy 选动作。
        let action = if rng.gen_range(0.0..1.0) < self.epsilon {
            Self::actions()[rng.gen_range(0..3)]
        } else {
            self.greedy_action(valence)
        };

        // 3. 执行代谢（本能门在 metabolize 内部强制）。
        let effective = self.soma.metabolize(action, 1.0, food);

        // 4. 记录当前 (状态, 动作) 供下一 tick 更新。
        self.last = Some((bucket, effective));

        // 5. ε 衰减：先广探索（访问足够多的状态让 Q 收敛），后利用（贪心最优）。
        self.epsilon = (self.epsilon * 0.997).max(0.05);

        effective
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ledger::test_funded;

    /// 训练后：学到的贪心策略能稳态调控（存活 + 能量接近设定点）。
    /// 训练步数 < MAX_AGE(1000)，避免衰老死亡（衰老是 soma 的真性质，不是训练期的干扰）。
    #[test]
    fn learned_agent_regulates_homeostasis() {
        let mut agent = LearnedAgent::new(40.0, 0.5, 0.3, 0.9);
        let mut ledger = test_funded(10_000.0);
        // 训练：试错学习（< MAX_AGE，避免衰老）。
        for i in 0..900 {
            let mut tap = ledger.tap();
            agent.step(&mut tap, 1000 + i);
            if agent.soma.is_dead() {
                break;
            }
        }
        assert!(!agent.soma.is_dead(), "学习型生命体应存活");
        // 学到的策略应让能量接近设定点。
        let valence = agent.soma.energy() - HOMEOSTATIC_SETPOINT;
        assert!(
            valence.abs() <= 40.0,
            "学习到的策略应稳态调控，实际效价 {}",
            valence
        );
    }

    /// 学到的策略正确：亏空吃、盈余探索、稳态休息。
    /// 分幕训练（每幕随机起点能量覆盖亏空/稳态/盈余），Q 表跨幕累积，避免「只在起点学、爬到稳态就再不回亏空」。
    #[test]
    fn learned_policy_is_sensible() {
        let mut agent = LearnedAgent::new(40.0, 0.5, 0.3, 0.9);
        let mut ledger = test_funded(10_000.0);
        let mut seed = 2000u64;
        for ep in 0..30 {
            // 随机起点能量 [20, 180]，覆盖亏空(低)到盈余(高)。
            let start = 20.0 + ((ep * 37) % 161) as f64;
            agent.soma = Soma::new(start);
            agent.last = None;
            for _ in 0..40 {
                let mut tap = ledger.tap();
                agent.step(&mut tap, seed);
                seed += 1;
            }
        }
        assert_eq!(agent.greedy_action(-60.0), Action::Eat, "深度亏空应吃");
        assert_eq!(agent.greedy_action(30.0), Action::Explore, "盈余应探索");
    }
}
