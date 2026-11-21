//! LSTM（长短期记忆）：教科书级复刻（Hochreiter & Schmidhuber 1997）。
//!
//! 门控 RNN：遗忘门 f、输入门 i、候选 c̃、输出门 o，细胞状态 c 允许长期记忆。
//! `f = σ(W_f·[h,x])`，`c = f⊙c + i⊙c̃`，`h = o⊙tanh(c)`。
//! 训练用数值梯度（有限差分），学习预测序列下一步。

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

/// 单隐藏层 LSTM（输入 1 维，输出 1 维，扁平参数）。
#[derive(Debug, Clone)]
pub struct Lstm {
    hidden: usize,
    params: Vec<f64>,
}

impl Lstm {
    pub fn new(hidden: usize, seed: u64) -> Self {
        let mut rng = StdRng::seed_from_u64(seed);
        // 参数：4 门 × (输入权重 hidden + 隐藏权重 hidden² + 偏置 hidden) + 输出权重 hidden + 输出偏置。
        let n = 4 * (hidden + hidden * hidden + hidden) + hidden + 1;
        let params = (0..n).map(|_| rng.gen_range(-0.5..0.5)).collect();
        Self { hidden, params }
    }

    /// 前向：返回输出序列。
    pub fn forward(&self, xs: &[f64]) -> Vec<f64> {
        let h = self.hidden;
        let mut c = vec![0.0; h];
        let mut hprev = vec![0.0; h];
        let mut ys = Vec::new();
        // 参数布局：每门 [w_ih (h), w_hh (h²), b (h)]，共 4 门，然后输出 [w_ho (h), b_o]。
        let gate_stride = h + h * h + h;
        for &x in xs {
            let mut gates = [vec![0.0; h], vec![0.0; h], vec![0.0; h], vec![0.0; h]];
            for (g, gate) in gates.iter_mut().enumerate() {
                let base = g * gate_stride;
                for i in 0..h {
                    let mut z = self.params[base + i] * x;
                    for j in 0..h {
                        z += self.params[base + h + i * h + j] * hprev[j];
                    }
                    z += self.params[base + h + h * h + i];
                    gate[i] = z;
                }
            }
            let mut c_new = vec![0.0; h];
            let mut h_new = vec![0.0; h];
            for i in 0..h {
                let f = sigmoid(gates[0][i]);
                let inp = sigmoid(gates[1][i]);
                let cand = gates[2][i].tanh();
                let o = sigmoid(gates[3][i]);
                c_new[i] = f * c[i] + inp * cand;
                h_new[i] = o * c_new[i].tanh();
            }
            // 输出层。
            let out_base = 4 * gate_stride;
            let mut y = 0.0;
            for i in 0..h {
                y += self.params[out_base + i] * h_new[i];
            }
            y += self.params[out_base + h];
            ys.push(y);
            c = c_new;
            hprev = h_new;
        }
        ys
    }

    /// 数值梯度训练一步（对每个参数扰动），返回损失。
    pub fn train_step(&mut self, xs: &[f64], targets: &[f64], lr: f64) -> f64 {
        let loss = |p: &Lstm| -> f64 {
            let ys = p.forward(xs);
            ys.iter()
                .zip(targets)
                .map(|(y, t)| (y - t).powi(2))
                .sum::<f64>()
                / targets.len() as f64
        };
        let base = loss(self);
        let eps = 1e-4;
        let mut grads = vec![0.0; self.params.len()];
        for i in 0..self.params.len() {
            let orig = self.params[i];
            self.params[i] = orig + eps;
            let up = loss(self);
            self.params[i] = orig;
            grads[i] = (up - base) / eps;
        }
        for i in 0..self.params.len() {
            self.params[i] -= lr * grads[i];
        }
        base
    }
}

fn sigmoid(z: f64) -> f64 {
    1.0 / (1.0 + (-z).exp())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 前向确定性：同输入同输出。
    #[test]
    fn lstm_forward_is_deterministic() {
        let lstm = Lstm::new(3, 1);
        let xs = vec![0.5, -0.3, 0.8];
        let y1 = lstm.forward(&xs);
        let y2 = lstm.forward(&xs);
        assert_eq!(y1, y2, "前向应确定");
    }

    /// 学习预测下一步（正弦序列），损失下降。
    #[test]
    fn lstm_learns_to_predict_next() {
        let mut lstm = Lstm::new(3, 42);
        let xs: Vec<f64> = (0..12).map(|i| (i as f64 * 0.5).sin()).collect();
        let targets: Vec<f64> = xs.iter().skip(1).copied().collect();
        let xs_input = xs[..11].to_vec();

        let before = lstm.train_step(&xs_input, &targets, 0.0);
        for _ in 0..30 {
            lstm.train_step(&xs_input, &targets, 0.01);
        }
        let ys = lstm.forward(&xs_input);
        let after: f64 = ys
            .iter()
            .zip(&targets)
            .map(|(y, t)| (y - t).powi(2))
            .sum::<f64>()
            / targets.len() as f64;
        assert!(after < before, "训练应降低损失：{} -> {}", before, after);
    }
}
