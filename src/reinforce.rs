//! 策略梯度（REINFORCE）：教科书级复刻（Williams 1992）。
//!
//! softmax 策略直接参数化动作概率 π(a) = softmax(θ)，用回报 G 做梯度上升：
//! `θ ← θ + lr·G·∇log π(a)`。这是策略梯度最原始的形式（无基线）。

use rand::Rng;

/// softmax 策略（单状态，多个动作）。
#[derive(Debug, Clone, PartialEq)]
pub struct SoftmaxPolicy {
    theta: Vec<f64>,
}

impl SoftmaxPolicy {
    pub fn new(n_actions: usize) -> Self {
        Self {
            theta: vec![0.0; n_actions],
        }
    }

    /// 动作概率 softmax(θ)。
    pub fn probs(&self) -> Vec<f64> {
        let max = self.theta.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let exps: Vec<f64> = self.theta.iter().map(|t| (t - max).exp()).collect();
        let sum: f64 = exps.iter().sum();
        exps.iter().map(|e| e / sum).collect()
    }

    /// 按 softmax 概率采样动作。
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

    /// 贪心最优动作。
    pub fn best_action(&self) -> usize {
        self.theta
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal))
            .map(|(i, _)| i)
            .unwrap()
    }

    /// REINFORCE 更新：θ += lr·G·∇log π(a)。
    pub fn update(&mut self, action: usize, ret: f64, lr: f64) {
        let probs = self.probs();
        for (i, theta_i) in self.theta.iter_mut().enumerate() {
            // ∇log π(a) = (1_{i==a} − π(i))。
            let grad = if i == action { 1.0 - probs[i] } else { -probs[i] };
            *theta_i += lr * ret * grad;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    /// REINFORCE 学会倾向最高回报的动作。
    #[test]
    fn reinforce_learns_best_action() {
        let rewards = [0.5, 0.3, 0.8]; // 动作 2 最优。
        let mut policy = SoftmaxPolicy::new(3);
        let mut rng = StdRng::seed_from_u64(42);
        for _ in 0..2000 {
            let a = policy.sample(&mut rng);
            let r = rewards[a];
            policy.update(a, r, 0.05);
        }
        assert_eq!(policy.best_action(), 2, "REINFORCE 应学会选动作 2");
        // 最优动作概率最高。
        let probs = policy.probs();
        assert!(probs[2] > probs[0] && probs[2] > probs[1], "最优动作概率应最高");
    }

    /// softmax 概率归一化：Σπ = 1。
    #[test]
    fn softmax_probs_sum_to_one() {
        let policy = SoftmaxPolicy::new(4);
        let probs = policy.probs();
        let sum: f64 = probs.iter().sum();
        assert!((sum - 1.0).abs() < 1e-9, "概率应归一化，实际 {}", sum);
    }
}
