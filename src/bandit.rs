//! 多臂老虎机（multi-armed bandit）：探索-利用权衡的教科书算法。
//!
//! 教科书级复刻（Sutton & Barto / 贝叶斯统计）：n 个臂各有未知奖励分布，
//! 目标是最大化累积奖励——核心张力在"利用已知最优" vs "探索未知更优"。
//! 复刻两种策略：ε-greedy、UCB1。

use rand::Rng;

/// 伯努利多臂老虎机环境：臂 i 以 `probs[i]` 概率给奖励 1。
#[derive(Debug, Clone, PartialEq)]
pub struct BernoulliBandit {
    probs: Vec<f64>,
}

impl BernoulliBandit {
    pub fn new(probs: Vec<f64>) -> Self {
        Self { probs }
    }

    pub fn n_arms(&self) -> usize {
        self.probs.len()
    }

    /// 最优臂（真概率最大）。
    pub fn best_arm(&self) -> usize {
        argmax(&self.probs)
    }

    /// 拉臂 `arm`，返回奖励（0 或 1）。
    pub fn pull(&self, arm: usize, rng: &mut impl Rng) -> f64 {
        if rng.gen_range(0.0..1.0) < self.probs[arm] {
            1.0
        } else {
            0.0
        }
    }
}

/// 老虎机策略接口：select（选臂）+ update（观察奖励后更新）。
pub trait Strategy {
    fn select(&mut self, rng: &mut impl Rng) -> usize;
    fn update(&mut self, arm: usize, reward: f64);
}

/// ε-greedy：以 ε 概率随机探索，否则贪心利用当前最优。
#[derive(Debug, Clone, PartialEq)]
pub struct EpsilonGreedy {
    epsilon: f64,
    counts: Vec<usize>,
    values: Vec<f64>,
}

impl EpsilonGreedy {
    pub fn new(n_arms: usize, epsilon: f64) -> Self {
        Self {
            epsilon,
            counts: vec![0; n_arms],
            values: vec![0.0; n_arms],
        }
    }
}

impl Strategy for EpsilonGreedy {
    fn select(&mut self, rng: &mut impl Rng) -> usize {
        if rng.gen_range(0.0..1.0) < self.epsilon {
            rng.gen_range(0..self.counts.len())
        } else {
            argmax(&self.values)
        }
    }

    fn update(&mut self, arm: usize, reward: f64) {
        self.counts[arm] += 1;
        let n = self.counts[arm] as f64;
        // 增量平均。
        self.values[arm] += (reward - self.values[arm]) / n;
    }
}

/// UCB1：选 argmax_i (均值_i + sqrt(2·ln N / n_i))，确定性乐观探索。
#[derive(Debug, Clone, PartialEq)]
pub struct Ucb1 {
    counts: Vec<usize>,
    values: Vec<f64>,
    total: usize,
}

impl Ucb1 {
    pub fn new(n_arms: usize) -> Self {
        Self {
            counts: vec![0; n_arms],
            values: vec![0.0; n_arms],
            total: 0,
        }
    }
}

impl Strategy for Ucb1 {
    fn select(&mut self, _rng: &mut impl Rng) -> usize {
        // 未拉过的臂优先（强制探索）。
        for (i, &c) in self.counts.iter().enumerate() {
            if c == 0 {
                return i;
            }
        }
        let n_total = self.total as f64;
        let mut best = 0;
        let mut best_score = f64::NEG_INFINITY;
        for i in 0..self.values.len() {
            let score = self.values[i] + (2.0 * n_total.ln() / self.counts[i] as f64).sqrt();
            if score > best_score {
                best_score = score;
                best = i;
            }
        }
        best
    }

    fn update(&mut self, arm: usize, reward: f64) {
        self.counts[arm] += 1;
        self.total += 1;
        let n = self.counts[arm] as f64;
        self.values[arm] += (reward - self.values[arm]) / n;
    }
}

/// 跑 `rounds` 轮，返回累积奖励。
pub fn run<S: Strategy>(
    bandit: &BernoulliBandit,
    strategy: &mut S,
    rounds: usize,
    rng: &mut impl Rng,
) -> f64 {
    let mut total = 0.0;
    for _ in 0..rounds {
        let arm = strategy.select(rng);
        let reward = bandit.pull(arm, rng);
        strategy.update(arm, reward);
        total += reward;
    }
    total
}

/// 返回最大值的下标。
fn argmax(xs: &[f64]) -> usize {
    xs.iter()
        .enumerate()
        .max_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(i, _)| i)
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    /// 两种策略都优于随机基线（均匀随机 = 平均概率 × 轮数）。
    #[test]
    fn bandit_strategies_beat_random() {
        let bandit = BernoulliBandit::new(vec![0.2, 0.5, 0.8]);
        let rounds = 2000;
        // 随机基线：均匀拉臂的期望奖励 = 平均概率 0.5 × 2000 = 1000。
        let random_baseline = (0.2 + 0.5 + 0.8) / 3.0 * rounds as f64;

        let mut rng = StdRng::seed_from_u64(42);
        let mut eg = EpsilonGreedy::new(3, 0.1);
        let eg_reward = run(&bandit, &mut eg, rounds, &mut rng);
        assert!(
            eg_reward > random_baseline,
            "ε-greedy 应优于随机：{} vs {}",
            eg_reward,
            random_baseline
        );

        let mut rng2 = StdRng::seed_from_u64(42);
        let mut ucb = Ucb1::new(3);
        let ucb_reward = run(&bandit, &mut ucb, rounds, &mut rng2);
        assert!(
            ucb_reward > random_baseline,
            "UCB1 应优于随机：{} vs {}",
            ucb_reward,
            random_baseline
        );
    }

    /// 策略收敛：拉最优臂的次数占比远高于随机（1/3）。
    #[test]
    fn bandit_converges_to_best_arm() {
        let bandit = BernoulliBandit::new(vec![0.1, 0.3, 0.9]);
        let rounds = 3000;
        let mut rng = StdRng::seed_from_u64(7);
        let mut ucb = Ucb1::new(3);
        let mut best_pulls = 0;
        for _ in 0..rounds {
            let arm = ucb.select(&mut rng);
            if arm == bandit.best_arm() {
                best_pulls += 1;
            }
            let reward = bandit.pull(arm, &mut rng);
            ucb.update(arm, reward);
        }
        let best_ratio = best_pulls as f64 / rounds as f64;
        assert!(
            best_ratio > 0.6,
            "UCB1 应大部分时间拉最优臂，实际占比 {}",
            best_ratio
        );
    }
}
