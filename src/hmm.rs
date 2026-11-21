//! 隐马尔可夫模型（HMM）：前向算法 + Viterbi 解码。
//!
//! 教科书级复刻（Rabiner 1989）：离散隐状态 + 观察序列，转移概率 + 发射概率。
//! 复刻两个核心算法：
//! - **前向算法**：计算观察序列的边际概率 P(obs)。
//! - **Viterbi 解码**：给定观察序列，推断最可能的隐状态序列。

/// 离散隐马尔可夫模型。
#[derive(Debug, Clone, PartialEq)]
pub struct Hmm {
    n_states: usize,
    n_obs: usize,
    start_prob: Vec<f64>,
    transition: Vec<Vec<f64>>,
    emission: Vec<Vec<f64>>,
}

impl Hmm {
    pub fn new(
        start_prob: Vec<f64>,
        transition: Vec<Vec<f64>>,
        emission: Vec<Vec<f64>>,
    ) -> Self {
        let n_states = start_prob.len();
        let n_obs = emission[0].len();
        Self {
            n_states,
            n_obs,
            start_prob,
            transition,
            emission,
        }
    }

    /// 前向算法：计算 P(观察序列)（对所有隐状态路径求和）。
    pub fn forward(&self, observations: &[usize]) -> f64 {
        if observations.is_empty() {
            return 0.0;
        }
        let t = observations.len();
        // α_t(i) = P(o_0..o_t, s_t = i)。
        let mut alpha = vec![0.0; self.n_states];
        for i in 0..self.n_states {
            alpha[i] = self.start_prob[i] * self.emission[i][observations[0]];
        }
        for &o in &observations[1..] {
            let mut next = vec![0.0; self.n_states];
            for j in 0..self.n_states {
                let sum: f64 = (0..self.n_states)
                    .map(|i| alpha[i] * self.transition[i][j])
                    .sum();
                next[j] = sum * self.emission[j][o];
            }
            alpha = next;
        }
        let _ = t;
        alpha.iter().sum()
    }

    /// Viterbi 解码：最可能的隐状态序列（对数概率避免下溢）。
    pub fn viterbi(&self, observations: &[usize]) -> Vec<usize> {
        let t = observations.len();
        if t == 0 {
            return vec![];
        }
        // 用对数概率。
        let log = |p: f64| p.max(1e-300).ln();
        let mut delta = vec![vec![f64::NEG_INFINITY; self.n_states]; t];
        let mut psi = vec![vec![0usize; self.n_states]; t];

        for i in 0..self.n_states {
            delta[0][i] = log(self.start_prob[i]) + log(self.emission[i][observations[0]]);
        }
        for tp in 1..t {
            for j in 0..self.n_states {
                let (best_i, best_val) = (0..self.n_states)
                    .map(|i| (i, delta[tp - 1][i] + log(self.transition[i][j])))
                    .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
                    .unwrap();
                psi[tp][j] = best_i;
                delta[tp][j] = best_val + log(self.emission[j][observations[tp]]);
            }
        }
        // 回溯。
        let mut path = vec![0usize; t];
        path[t - 1] = (0..self.n_states)
            .max_by(|&a, &b| {
                delta[t - 1][a]
                    .partial_cmp(&delta[t - 1][b])
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .unwrap();
        for tp in (1..t).rev() {
            path[tp - 1] = psi[tp][path[tp]];
        }
        path
    }
}

/// 从 HMM 采样一条 (状态序列, 观察序列)。
pub fn sample_sequence<R: rand::Rng + ?Sized>(
    hmm: &Hmm,
    len: usize,
    rng: &mut R,
) -> (Vec<usize>, Vec<usize>) {
    let n_states = hmm.start_prob.len();
    let n_obs = hmm.emission[0].len();
    // 采样初始状态。
    let mut s = sample_categorical(&hmm.start_prob, n_states, rng);
    let mut states = vec![s];
    let mut obs = Vec::new();
    for _ in 0..len {
        // 发射。
        let o = sample_categorical(&hmm.emission[s], n_obs, rng);
        obs.push(o);
        // 转移。
        s = sample_categorical(&hmm.transition[s], n_states, rng);
        states.push(s);
    }
    states.pop(); // 去掉多余的末状态。
    (states, obs)
}

/// 按概率分布采样类别。
fn sample_categorical<R: rand::Rng + ?Sized>(probs: &[f64], n: usize, rng: &mut R) -> usize {
    let u: f64 = rng.gen_range(0.0..1.0);
    let mut acc = 0.0;
    for i in 0..n {
        acc += probs[i];
        if u < acc {
            return i;
        }
    }
    n - 1
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    /// 标准两状态 HMM（天气 → 活动）。
    fn weather_hmm() -> Hmm {
        Hmm::new(
            vec![0.6, 0.4],                                   // 初始：晴/雨
            vec![vec![0.7, 0.3], vec![0.4, 0.6]],             // 转移
            vec![vec![0.6, 0.3, 0.1], vec![0.1, 0.4, 0.5]],   // 发射：散步/购物/在家
        )
    }

    /// 前向算法：P(观察序列) 是合法概率。
    #[test]
    fn forward_returns_valid_probability() {
        let hmm = weather_hmm();
        let obs = [0, 1, 2, 0, 1];
        let p = hmm.forward(&obs);
        assert!((0.0..=1.0).contains(&p), "P(obs) 应在 [0,1]，实际 {}", p);
        // 已知序列的概率非零。
        assert!(p > 0.0);
    }

    /// Viterbi 从采样序列恢复隐状态（正确率显著高于随机基线 50%）。
    #[test]
    fn viterbi_recovers_hidden_states() {
        let hmm = weather_hmm();
        let mut rng = StdRng::seed_from_u64(42);
        let mut correct = 0;
        let total = 200;
        for _ in 0..total {
            let (states, obs) = sample_sequence(&hmm, 15, &mut rng);
            let decoded = hmm.viterbi(&obs);
            for (s, d) in states.iter().zip(&decoded) {
                if s == d {
                    correct += 1;
                }
            }
        }
        let accuracy = correct as f64 / (total * 15) as f64;
        assert!(
            accuracy > 0.55,
            "Viterbi 应显著优于随机（50%），实际 {}",
            accuracy
        );
    }
}
