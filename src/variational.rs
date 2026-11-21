//! 变分推理（variational）：FEP 的完整形态——用**变分后验 q(s)** 逼近**真后验 p(s|o)**。
//!
//! 与 `generative`（delta 规则点估计）的区别：这里显式维护一个**分布**（高斯信念），
//! 通过最小化**自由能 F = E_q[log q] − E_q[log p(o,s)]**（= −ELBO）来更新信念，
//! 从而把"不确定性的降低"纳入推理——这是 FEP 里"脑 = 变分贝叶斯推理"的核心。
//!
//! 生成模型：观察 `o ~ N(s, σ_obs²)`（隐状态 s + 高斯噪声），先验 `s ~ N(s₀, σ₀²)`。
//! 变分后验 `q(s) = N(μ, σ²)`。对线性高斯模型，自由能有解析梯度，且精确后验也是高斯
//! （共轭），故可用解析解作为"真后验"基准，验证变分梯度下降是否收敛到它。

/// 高斯信念 q(s) = N(mean, variance)。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GaussianBelief {
    pub mean: f64,
    pub variance: f64,
}

/// 变分推理器：从噪声观察推断隐状态。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VariationalInference {
    belief: GaussianBelief,
    /// 观察噪声方差 σ_obs²。
    obs_noise: f64,
    /// 先验均值 s₀。
    prior_mean: f64,
    /// 先验方差 σ₀²。
    prior_var: f64,
    /// 过程噪声方差：隐状态随机游走（s_t = s_{t-1} + 过程噪声），决定对突变的灵敏性。
    /// 越大越灵敏（跟踪突变），越小越去噪（平滑）。
    process_noise: f64,
}

impl VariationalInference {
    pub fn new(prior_mean: f64, prior_var: f64, obs_noise: f64) -> Self {
        Self {
            belief: GaussianBelief {
                mean: prior_mean,
                variance: prior_var,
            },
            obs_noise,
            prior_mean,
            prior_var,
            process_noise: 0.0,
        }
    }

    /// 设定过程噪声（隐状态随机游走强度）。
    pub fn with_process_noise(mut self, process_noise: f64) -> Self {
        self.process_noise = process_noise;
        self
    }

    pub fn belief(&self) -> GaussianBelief {
        self.belief
    }

    /// 自由能 F = E_q[log q(s)] − E_q[log p(o|s)] − E_q[log p(s)]（对高斯 q 的解析式，含常数项）。
    /// 最小化 F = 最大化 ELBO = 逼近真后验。
    pub fn free_energy(&self, observation: f64) -> f64 {
        let m = self.belief.mean;
        let v = self.belief.variance;
        let so = self.obs_noise;
        let s0 = self.prior_mean;
        let sp = self.prior_var;
        let pi2 = 2.0 * std::f64::consts::PI;

        // E_q[log q(s)] = -0.5 ln(2πv) - 0.5
        let e_log_q = -0.5 * (pi2 * v).ln() - 0.5;
        // -E_q[log p(o|s)] = +0.5 ln(2πσ_obs²) + [(o-m)² + v]/(2σ_obs²)
        let neg_e_log_lik = 0.5 * (pi2 * so).ln() + ((observation - m).powi(2) + v) / (2.0 * so);
        // -E_q[log p(s)] = +0.5 ln(2πσ₀²) + [(m-s₀)² + v]/(2σ₀²)
        let neg_e_log_prior = 0.5 * (pi2 * sp).ln() + ((m - s0).powi(2) + v) / (2.0 * sp);

        e_log_q + neg_e_log_lik + neg_e_log_prior
    }

    /// 变分更新一步：梯度下降最小化自由能（逼近真后验，不是解析解）。
    pub fn observe(&mut self, observation: f64, lr_mean: f64, lr_var: f64) {
        let m = self.belief.mean;
        let v = self.belief.variance;
        let so = self.obs_noise;
        let s0 = self.prior_mean;
        let sp = self.prior_var;

        // dF/dμ = (μ − o)/σ_obs² + (μ − s₀)/σ₀²
        let d_mean = (m - observation) / so + (m - s0) / sp;
        // dF/dv = −1/(2v) + 1/(2σ_obs²) + 1/(2σ₀²)
        let d_var = -1.0 / (2.0 * v) + 1.0 / (2.0 * so) + 1.0 / (2.0 * sp);

        self.belief.mean -= lr_mean * d_mean;
        self.belief.variance = (v - lr_var * d_var).max(1e-6);
    }

    /// 精确后验（高斯共轭解析解）：作为"真后验"基准，验证变分逼近是否收敛。
    pub fn exact_posterior(&self, observation: f64) -> GaussianBelief {
        let prec_obs = 1.0 / self.obs_noise;
        let prec_prior = 1.0 / self.prior_var;
        let prec_post = prec_obs + prec_prior;
        GaussianBelief {
            mean: (observation * prec_obs + self.prior_mean * prec_prior) / prec_post,
            variance: 1.0 / prec_post,
        }
    }

    /// 递推贝叶斯更新（在线感知）：用**当前信念**作为先验，观察后得到精确后验。
    /// 即标量 Kalman 滤波（隐状态随机游走 + 观察噪声）——预测步让方差 + 过程噪声，
    /// 更新步用观察。过程噪声控制"去噪 vs 灵敏"的平衡。
    pub fn observe_recursive(&mut self, observation: f64) {
        // 预测步：隐状态随机游走，方差 + 过程噪声（对突变更开放）。
        let pred_var = self.belief.variance + self.process_noise;
        // 更新步：用观察。
        let prec_obs = 1.0 / self.obs_noise;
        let prec_prior = 1.0 / pred_var;
        let prec_post = prec_obs + prec_prior;
        let new_mean = (observation * prec_obs + self.belief.mean * prec_prior) / prec_post;
        let new_var = 1.0 / prec_post;
        self.belief = GaussianBelief {
            mean: new_mean,
            variance: new_var,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 变分梯度下降收敛到精确后验（真后验近似的核心证据）。
    #[test]
    fn variational_inference_converges_to_true_posterior() {
        // 隐状态真值约 5，观察带噪声。先验 N(0, 100)，观察噪声 1。
        let mut vi = VariationalInference::new(0.0, 100.0, 1.0);
        let observation = 5.3;
        let exact = vi.exact_posterior(observation);

        for _ in 0..2000 {
            vi.observe(observation, 0.5, 1.0);
        }

        assert!(
            (vi.belief().mean - exact.mean).abs() < 0.05,
            "变分均值未收敛到真后验：变分 {} vs 精确 {}",
            vi.belief().mean,
            exact.mean
        );
        assert!(
            (vi.belief().variance - exact.variance).abs() < 0.05,
            "变分方差未收敛到真后验：变分 {} vs 精确 {}",
            vi.belief().variance,
            exact.variance
        );
    }

    /// 观察降低不确定性：后验方差 < 先验方差（信息增益）。
    #[test]
    fn observation_reduces_uncertainty() {
        let mut vi = VariationalInference::new(0.0, 100.0, 1.0);
        let prior_var = vi.belief().variance;
        for _ in 0..500 {
            vi.observe(5.0, 0.5, 0.05);
        }
        assert!(
            vi.belief().variance < prior_var,
            "观察应降低不确定性：先验 {} → 后验 {}",
            prior_var,
            vi.belief().variance
        );
    }

    /// 自由能递减：变分更新让自由能单调下降（逼近后验）。
    #[test]
    fn free_energy_decreases_with_observations() {
        let mut vi = VariationalInference::new(0.0, 100.0, 1.0);
        let before = vi.free_energy(5.0);
        for _ in 0..500 {
            vi.observe(5.0, 0.5, 0.05);
        }
        let after = vi.free_energy(5.0);
        assert!(after < before, "自由能应递减：{} → {}", before, after);
    }
}
