//! 手写 RNN（Elman 网络）：教科书级复刻（递归神经网络 + BPTT）。
//!
//! 结构：h_t = tanh(W_ih·x_t + W_hh·h_{t−1} + b_h)，y_t = W_ho·h_t + b_o。
//! 用 BPTT（沿时间反向传播）训练，最小化均方误差。
//! 任务：学习预测序列的下一步（复制前值）。

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

/// 单隐藏层 RNN（输入 1 维，输出 1 维）。
#[derive(Debug, Clone)]
pub struct Rnn {
    hidden: usize,
    w_ih: Vec<f64>,   // hidden × 1
    w_hh: Vec<f64>,   // hidden × hidden
    b_h: Vec<f64>,
    w_ho: Vec<f64>,   // 1 × hidden
    b_o: f64,
}

impl Rnn {
    pub fn new(hidden: usize, seed: u64) -> Self {
        let mut rng = StdRng::seed_from_u64(seed);
        let rand = |rng: &mut StdRng| rng.gen_range(-1.0..1.0);
        Self {
            hidden,
            w_ih: (0..hidden).map(|_| rand(&mut rng)).collect(),
            w_hh: (0..hidden * hidden).map(|_| rand(&mut rng)).collect(),
            b_h: vec![0.0; hidden],
            w_ho: (0..hidden).map(|_| rand(&mut rng)).collect(),
            b_o: 0.0,
        }
    }

    /// 前向：返回 (输出序列, 隐藏状态序列)。
    pub fn forward(&self, xs: &[f64]) -> (Vec<f64>, Vec<Vec<f64>>) {
        let mut hs = Vec::new();
        let mut h = vec![0.0; self.hidden];
        let mut ys = Vec::new();
        for &x in xs {
            let mut new_h = vec![0.0; self.hidden];
            for i in 0..self.hidden {
                let mut z = self.b_h[i] + self.w_ih[i] * x;
                for j in 0..self.hidden {
                    z += self.w_hh[i * self.hidden + j] * h[j];
                }
                new_h[i] = z.tanh();
            }
            h = new_h;
            let mut y = self.b_o;
            for i in 0..self.hidden {
                y += self.w_ho[i] * h[i];
            }
            ys.push(y);
            hs.push(h.clone());
        }
        (ys, hs)
    }

    /// BPTT 训练一步（一个序列），返回 MSE。
    pub fn train_step(&mut self, xs: &[f64], targets: &[f64], lr: f64) -> f64 {
        let (ys, hs) = self.forward(xs);
        let t = xs.len();

        // 输出层梯度。
        let mut dh_next = vec![0.0; self.hidden];
        let mut dw_ih = vec![0.0; self.hidden];
        let mut dw_hh = vec![0.0; self.hidden * self.hidden];
        let mut db_h = vec![0.0; self.hidden];
        let mut dw_ho = vec![0.0; self.hidden];
        let mut db_o = 0.0;
        let mut loss = 0.0;

        for tp in (0..t).rev() {
            let dy = ys[tp] - targets[tp];
            loss += dy * dy;
            db_o += dy;
            for i in 0..self.hidden {
                dw_ho[i] += dy * hs[tp][i];
                dh_next[i] += dy * self.w_ho[i];
            }
            // 隐藏层梯度（tanh 导数 1 - h²）。
            let mut dh = vec![0.0; self.hidden];
            for i in 0..self.hidden {
                let g = dh_next[i] * (1.0 - hs[tp][i] * hs[tp][i]);
                dh[i] = g;
                db_h[i] += g;
                dw_ih[i] += g * xs[tp];
                let prev_h = if tp > 0 { &hs[tp - 1] } else { &vec![0.0; self.hidden] };
                for j in 0..self.hidden {
                    dw_hh[i * self.hidden + j] += g * prev_h[j];
                }
            }
            // 沿时间回传。
            let mut dh_back = vec![0.0; self.hidden];
            for i in 0..self.hidden {
                for j in 0..self.hidden {
                    dh_back[i] += dh[j] * self.w_hh[j * self.hidden + i];
                }
            }
            dh_next = dh_back;
        }

        // 更新。
        for i in 0..self.hidden {
            self.w_ih[i] -= lr * dw_ih[i];
            self.b_h[i] -= lr * db_h[i];
            self.w_ho[i] -= lr * dw_ho[i];
        }
        for i in 0..self.hidden * self.hidden {
            self.w_hh[i] -= lr * dw_hh[i];
        }
        self.b_o -= lr * db_o;

        loss / t as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 学习"复制前一个输入"：输入 [s0,s1,s2,...]，target [s1,s2,s3,...]。
    #[test]
    fn rnn_learns_to_predict_next() {
        let mut rnn = Rnn::new(4, 42);
        // 序列：正弦波，预测下一步。
        let xs: Vec<f64> = (0..20).map(|i| (i as f64 * 0.5).sin()).collect();
        let targets: Vec<f64> = xs.iter().skip(1).copied().collect();
        let xs_input = xs[..19].to_vec();

        let loss_before = rnn.train_step(&xs_input, &targets, 0.0); // 只算损失不更新（lr=0）。
        for _ in 0..500 {
            rnn.train_step(&xs_input, &targets, 0.01);
        }
        let (ys, _) = rnn.forward(&xs_input);
        let loss_after: f64 = ys
            .iter()
            .zip(&targets)
            .map(|(y, t)| (y - t).powi(2))
            .sum::<f64>()
            / targets.len() as f64;
        assert!(
            loss_after < loss_before,
            "训练应降低损失：{} -> {}",
            loss_before,
            loss_after
        );
    }

    /// 前向确定性：同输入同输出。
    #[test]
    fn rnn_forward_is_deterministic() {
        let rnn = Rnn::new(3, 1);
        let xs = vec![0.5, -0.3, 0.8];
        let (y1, _) = rnn.forward(&xs);
        let (y2, _) = rnn.forward(&xs);
        assert_eq!(y1, y2, "前向应确定");
    }
}
