//! Actor-Critic：教科书级复刻（Barto et al. 1983）。
//!
//! Actor（softmax 策略）与 Critic（价值函数 V）同时学习，共享 **TD 误差 δ = r − V**
//! 作为信号：Critic 更新 V，Actor 用 δ（advantage）更新策略。比 REINFORCE（用完整回报）更稳。

use rand::Rng;

/// Actor-Critic（单状态，多个动作）。
#[derive(Debug, Clone, PartialEq)]
pub struct ActorCritic {
    theta: Vec<f64>, // Actor 参数。
    value: f64,      // Critic 状态价值 V。
}

impl ActorCritic {
    pub fn new(n_actions: usize) -> Self {
        Self {
            theta: vec![0.0; n_actions],
            value: 0.0,
        }
    }

    /// 动作概率 softmax(θ)。
    pub fn probs(&self) -> Vec<f64> {
        let max = self.theta.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let exps: Vec<f64> = self.theta.iter().map(|t| (t - max).exp()).collect();
        let sum: f64 = exps.iter().sum();
        exps.iter().map(|e| e / sum).collect()
    }

    pub fn sample(&self, rng: &mut impl Rng) -> usize {
        let probs = self.probs();
        let u: f64 = rng.gen_range(0.0..1.0);
        let mut acc = 0.0;
        for (i, p) in probs.iter().enumerate() {
            acc += p;
            if u < acc {
                return i;
            }
        }
        probs.len() - 1
    }

    pub fn best_action(&self) -> usize {
        self.theta
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal))
            .map(|(i, _)| i)
            .unwrap()
    }

    /// 一步更新：TD 误差 δ = r − V，同时更新 Critic（V）和 Actor（θ）。
    pub fn update(&mut self, action: usize, reward: f64, lr_actor: f64, lr_critic: f64) {
        let td_error = reward - self.value;
        // Critic 更新 V。
        self.value += lr_critic * td_error;
        // Actor 用 δ 更新 softmax 策略。
        let probs = self.probs();
        for (i, theta_i) in self.theta.iter_mut().enumerate() {
            let grad = if i == action { 1.0 - probs[i] } else { -probs[i] };
            *theta_i += lr_actor * td_error * grad;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    /// Actor-Critic 学会倾向最高回报的动作。
    #[test]
    fn actor_critic_learns_best_action() {
        let rewards = [0.5, 0.3, 0.8]; // 动作 2 最优。
        let mut ac = ActorCritic::new(3);
        let mut rng = StdRng::seed_from_u64(42);
        for _ in 0..3000 {
            let a = ac.sample(&mut rng);
            let r = rewards[a];
            ac.update(a, r, 0.05, 0.1);
        }
        assert_eq!(ac.best_action(), 2, "Actor-Critic 应学会选动作 2");
        let probs = ac.probs();
        assert!(probs[2] > probs[0] && probs[2] > probs[1], "最优动作概率应最高");
    }

    /// Critic 收敛到期望回报（≈ 最优动作的 reward 0.8）。
    #[test]
    fn critic_converges_to_expected_reward() {
        let rewards = [0.5, 0.3, 0.8];
        let mut ac = ActorCritic::new(3);
        let mut rng = StdRng::seed_from_u64(1);
        for _ in 0..5000 {
            let a = ac.sample(&mut rng);
            ac.update(a, rewards[a], 0.05, 0.1);
        }
        // 收敛后大部分时间选最优动作，Critic 应接近 0.8。
        assert!(
            (ac.value - 0.8).abs() < 0.1,
            "Critic 应收敛到期望回报 0.8，实际 {}",
            ac.value
        );
    }
}
