//! 粒子滤波（particle filter）：非线性非高斯的贝叶斯滤波（蒙特卡洛近似后验）。
//!
//! 教科书级复刻（贝叶斯滤波 / SMC）：用一组加权粒子近似后验分布，
//! 每步"预测（粒子 + 过程噪声）→ 更新（观察似然加权）→ 重采样"。
//! 比 `variational`（Kalman，线性高斯）更一般——可处理非线性/非高斯系统。

use rand::Rng;

/// 粒子滤波：粒子近似隐状态后验。
#[derive(Debug, Clone, PartialEq)]
pub struct ParticleFilter {
    particles: Vec<f64>,
    weights: Vec<f64>,
    process_noise: f64,
    obs_noise: f64,
}

impl ParticleFilter {
    /// 初始粒子均匀分布在 `[-spread, spread]`（无先验知识）。
    pub fn new(n_particles: usize, process_noise: f64, obs_noise: f64, rng: &mut impl Rng) -> Self {
        let spread = 50.0;
        let particles: Vec<f64> = (0..n_particles)
            .map(|_| rng.gen_range(-spread..=spread))
            .collect();
        let weights = vec![1.0 / n_particles as f64; n_particles];
        Self {
            particles,
            weights,
            process_noise,
            obs_noise,
        }
    }

    /// 后验均值（粒子加权平均）：对隐状态的估计。
    pub fn estimate(&self) -> f64 {
        self.particles
            .iter()
            .zip(&self.weights)
            .map(|(p, w)| p * w)
            .sum()
    }

    /// 一步：预测 → 更新 → 重采样。返回后验均值。
    pub fn observe(&mut self, observation: f64, rng: &mut impl Rng) -> f64 {
        // 1. 预测：每个粒子 + 过程噪声（隐状态随机游走）。
        for p in &mut self.particles {
            *p += gaussian_noise(rng) * self.process_noise;
        }
        // 2. 更新：权重 = 似然 p(obs | particle) = N(obs; particle, obs_noise)。
        let mut sum = 0.0;
        for (p, w) in self.particles.iter().zip(&mut self.weights) {
            *w = gaussian_pdf(observation, *p, self.obs_noise);
            sum += *w;
        }
        // 3. 归一化。
        if sum > 0.0 {
            for w in &mut self.weights {
                *w /= sum;
            }
        } else {
            // 退化：均匀重置。
            let n = self.weights.len();
            for w in &mut self.weights {
                *w = 1.0 / n as f64;
            }
        }
        // 4. 系统重采样（消除粒子退化）。
        self.particles = systematic_resample(&self.particles, &self.weights, rng);
        // 重采样后权重均匀。
        let n = self.weights.len();
        for w in &mut self.weights {
            *w = 1.0 / n as f64;
        }
        self.estimate()
    }
}

/// 高斯 PDF。
fn gaussian_pdf(x: f64, mean: f64, var: f64) -> f64 {
    (-(x - mean).powi(2) / (2.0 * var)).exp() / (2.0 * std::f64::consts::PI * var).sqrt()
}

/// 标准正态噪声（Box-Muller）。
fn gaussian_noise(rng: &mut impl Rng) -> f64 {
    let u1: f64 = rng.gen_range(1e-9..1.0);
    let u2: f64 = rng.gen_range(0.0..1.0);
    (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
}

/// 系统重采样：按权重复制粒子。
fn systematic_resample(particles: &[f64], weights: &[f64], rng: &mut impl Rng) -> Vec<f64> {
    let n = particles.len();
    let mut cum = Vec::with_capacity(n);
    let mut acc = 0.0;
    for w in weights {
        acc += w;
        cum.push(acc);
    }
    let u0 = rng.gen_range(0.0..1.0 / n as f64);
    let mut resampled = Vec::with_capacity(n);
    let mut j = 0;
    for i in 0..n {
        let u = u0 + i as f64 / n as f64;
        while cum[j] < u {
            j += 1;
        }
        resampled.push(particles[j]);
    }
    resampled
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    /// 粒子滤波从噪声观察追踪真实隐状态（后验均值误差 < 观察噪声）。
    #[test]
    fn particle_filter_tracks_hidden_state() {
        let mut rng = StdRng::seed_from_u64(42);
        let mut pf = ParticleFilter::new(500, 1.0, 4.0, &mut rng);
        let mut x_true = 0.0;
        let mut total_err = 0.0;
        let mut total_obs_err = 0.0;
        for i in 0..100 {
            // 真实隐状态缓慢变化。
            x_true += 0.3 * (i as f64 * 0.1).sin();
            let obs = x_true + gaussian_noise(&mut rng) * 4.0;
            let est = pf.observe(obs, &mut rng);
            total_err += (est - x_true).abs();
            total_obs_err += (obs - x_true).abs();
        }
        let avg_err = total_err / 100.0;
        let avg_obs_err = total_obs_err / 100.0;
        assert!(
            avg_err < avg_obs_err,
            "粒子滤波应去噪（估计误差 < 观察误差）：估计 {} vs 观察 {}",
            avg_err,
            avg_obs_err
        );
    }

    /// 粒子数影响精度：更多粒子 → 估计更准（收敛性）。
    #[test]
    fn more_particles_give_better_estimate() {
        let mut rng = StdRng::seed_from_u64(1);
        let mut coarse = ParticleFilter::new(50, 1.0, 3.0, &mut rng);
        let mut rng2 = StdRng::seed_from_u64(2);
        let mut fine = ParticleFilter::new(2000, 1.0, 3.0, &mut rng2);

        let mut x_true = 0.0;
        let mut coarse_err = 0.0;
        let mut fine_err = 0.0;
        for i in 0..80 {
            x_true += 0.5 * (i as f64 * 0.1).cos();
            let obs = x_true + gaussian_noise(&mut rng) * 3.0;
            coarse_err += (coarse.observe(obs, &mut rng) - x_true).abs();
            fine_err += (fine.observe(obs, &mut rng2) - x_true).abs();
        }
        assert!(
            fine_err < coarse_err,
            "更多粒子应更准：粗 {} vs 细 {}",
            coarse_err,
            fine_err
        );
    }
}
