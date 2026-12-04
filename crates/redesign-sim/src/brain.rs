//! C3 脑 + C4 记忆的最小实现（2026-12-04）。
//!
//! 规格来源：`docs/redesign/26-SIM-SPEC-合并稿.md` §1.5（体→脑归一化 + 延迟队列）、
//! §5（脑→体：量化输出 + 带宽/能量成本）、§1.7（`candidate_value` 的输入白名单）。
//!
//! # 设计原则（防「手植」）
//! 1. **输入白名单**：脑只能看到 `Sense` 的 5 个字段；拿不到 `Sim`、资源全图、账本、谱系数、存活时长。
//! 2. **无奖励**：`candidate_value` 不含「靠近资源/避免死亡/繁殖成功」等项；它只是
//!    `W · [h; sense; goal]` 的线性读出，权重由基因组给出，**没有任何实验者写死的目标**。
//! 3. **成本**：每次前向传播付 `c_compute`，每个非零输出通道付 `c_output`，从 `e_store` 扣。
//! 4. **确定性**：脑内无 RNG；噪声只在体→脑采样时由 `derive_seed` 生成。
//!
//! # 刻意不做
//! - 不做「学习」（权重不更新）——那是 C5 进化的职责。
//! - 不做「内容特异记忆的检索」的复杂形式——只做最近 K 条按线索相似度加权读取。

use crate::rng::SplitMix64;

pub const S_DIM: usize = 5; // 体→脑信号维度（26 §1.5 白名单）
pub const H_DIM: usize = 8; // 内部状态
pub const G_DIM: usize = 4; // 跨 tick 目标
pub const A_DIM: usize = 6; // 动作通道：4 运动 + 1 代谢分配 + 1 生长
pub const K_MEM: usize = 8; // 记忆容量
pub const C_DIM: usize = 4; // 记忆内容维度

/// 体→脑的 5 维信号（26 §1.5 白名单，**不含**世界全图/账本/谱系）。
#[derive(Clone, Copy, Debug, Default)]
pub struct Sense {
    pub e_dev: f64,     // 储能偏差（归一化）
    pub damage: f64,    // 损伤
    pub m_load: f64,    // 组织负荷
    pub local_r: f64,   // 局部资源
    pub pred_err: f64,  // 上一步预测误差
}

impl Sense {
    pub fn to_vec(self) -> [f64; S_DIM] {
        [self.e_dev, self.damage, self.m_load, self.local_r, self.pred_err]
    }
}

/// 一条记忆（26 §1 的 MemoryRecord 子集）。
#[derive(Clone, Copy, Debug, Default)]
pub struct Trace {
    pub content: [f64; C_DIM],
    pub valence: f64,
    pub strength: f64,
}

/// 脑 + 记忆。
#[derive(Clone, Debug)]
pub struct Brain {
    pub h: [f64; H_DIM],
    pub goal: [f64; G_DIM],
    pub pred_err: f64,
    /// 体→脑快通道（延迟 1 tick）。
    fast: [Sense; 1],
    /// 体→脑慢通道（延迟 10 tick）。
    slow: [Sense; 10],
    pub mem: Vec<Trace>,
    /// 权重：由基因组解码（此处用确定性哈希生成，C5 接入后改）。
    w_in: [f64; H_DIM * (S_DIM * 2 + H_DIM + G_DIM)],
    w_out: [f64; A_DIM * H_DIM],
}

impl Brain {
    /// 从基因组字节解码权重（确定性；权重范围 [-1,1]）。
    pub fn from_genome(genome: &[u8; 32]) -> Self {
        let mut rng = SplitMix64::new(genome_seed(genome));
        let mut w_in = [0.0f64; H_DIM * (S_DIM * 2 + H_DIM + G_DIM)];
        for v in w_in.iter_mut() {
            *v = rng.next_normal() * 0.5;
        }
        let mut w_out = [0.0f64; A_DIM * H_DIM];
        for v in w_out.iter_mut() {
            *v = rng.next_normal() * 0.5;
        }
        Brain {
            h: [0.0; H_DIM],
            goal: [0.0; G_DIM],
            pred_err: 0.0,
            fast: [Sense::default(); 1],
            slow: [Sense::default(); 10],
            mem: Vec::new(),
            w_in,
            w_out,
        }
    }

    /// 体→脑：把本 tick 的体感写入队列（延迟由队列长度实现）。
    pub fn sense(&mut self, s: Sense) {
        // 慢通道：shift 后写末尾（10 tick 后读出）
        self.slow.copy_within(1.., 0);
        self.slow[9] = s;
        self.fast[0] = s;
    }

    /// 脑前向：读延迟信号 → 更新 h/goal/pred_err → 输出动作。
    /// 返回 (动作, 计算成本)。**成本按输出绝对值计**（26 §5.2）。
    pub fn forward(&mut self, c_compute: f64, c_output: f64) -> ([f64; A_DIM], f64) {
        let fast = self.fast[0];
        let slow = self.slow[0];
        // 拼接输入（白名单：只有 Sense 字段 + h + goal）
        let mut inp = [0.0f64; S_DIM * 2 + H_DIM + G_DIM];
        inp[..S_DIM].copy_from_slice(&fast.to_vec());
        inp[S_DIM..S_DIM * 2].copy_from_slice(&slow.to_vec());
        inp[S_DIM * 2..S_DIM * 2 + H_DIM].copy_from_slice(&self.h);
        inp[S_DIM * 2 + H_DIM..].copy_from_slice(&self.goal);

        let mut h_new = [0.0f64; H_DIM];
        for i in 0..H_DIM {
            let mut acc = 0.0;
            for j in 0..inp.len() {
                acc += self.w_in[i * inp.len() + j] * inp[j];
            }
            h_new[i] = acc.tanh();
        }
        // 预测误差：h 的变化量（不是外部奖励）
        let mut pe = 0.0;
        for i in 0..H_DIM {
            pe += (h_new[i] - self.h[i]).abs();
        }
        self.pred_err = pe / H_DIM as f64;
        self.h = h_new;

        // 目标：h 的线性投影（跨 tick 保持）
        for g in 0..G_DIM {
            let mut acc = 0.0;
            for i in 0..H_DIM {
                acc += self.h[i] * ((i as f64 + 1.0) * (g as f64 + 1.0)).sin();
            }
            self.goal[g] = acc.tanh();
        }

        // 输出（量化到 [-1,1]）
        let mut a = [0.0f64; A_DIM];
        let mut out_abs = 0.0;
        for j in 0..A_DIM {
            let mut acc = 0.0;
            for i in 0..H_DIM {
                acc += self.w_out[j * H_DIM + i] * self.h[i];
            }
            let v = acc.tanh();
            // 量化到 1/256 步长（26 §5.2：定宽量化）
            a[j] = (v * 256.0).round() / 256.0;
            out_abs += a[j].abs();
        }
        let cost = c_compute + c_output * out_abs;
        (a, cost)
    }

    /// 记忆写入（**只由事件 + 身体后果触发**，26 §1）。
    pub fn write_trace(&mut self, content: [f64; C_DIM], valence: f64) {
        if self.mem.len() >= K_MEM {
            // 淘汰最弱
            let (idx, _) = self
                .mem
                .iter()
                .enumerate()
                .min_by(|a, b| a.1.strength.partial_cmp(&b.1.strength).unwrap())
                .unwrap();
            self.mem.remove(idx);
        }
        self.mem.push(Trace {
            content,
            valence,
            strength: valence.abs(),
        });
    }

    /// 记忆读取：按当前线索的相似度加权（内容特异）。
    pub fn read_mem(&self, cue: [f64; C_DIM]) -> f64 {
        let mut num = 0.0;
        let mut den = 0.0;
        for t in &self.mem {
            let mut dot = 0.0;
            let mut na = 0.0;
            let mut nb = 0.0;
            for i in 0..C_DIM {
                dot += t.content[i] * cue[i];
                na += t.content[i] * t.content[i];
                nb += cue[i] * cue[i];
            }
            let sim = if na > 0.0 && nb > 0.0 {
                dot / (na.sqrt() * nb.sqrt())
            } else {
                0.0
            };
            let w = t.strength * sim.max(0.0);
            num += w * t.valence;
            den += w;
        }
        if den > 0.0 { num / den } else { 0.0 }
    }
}

fn genome_seed(g: &[u8; 32]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in g {
        h ^= b as u64;
        h = h.wrapping_mul(0x100_0000_01b3);
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_from_genome() {
        let g = [7u8; 32];
        let mut a = Brain::from_genome(&g);
        let mut b = Brain::from_genome(&g);
        let (aa, ca) = a.forward(0.001, 0.001);
        let (bb, cb) = b.forward(0.001, 0.001);
        assert_eq!(aa, bb);
        assert_eq!(ca, cb);
    }

    #[test]
    fn different_genome_differs() {
        // 全零输入下 h 恒为 0（tanh(0)=0），两基因组输出必然相同——必须给非零输入才测得出差异。
        let s = Sense { e_dev: 0.7, damage: 0.2, m_load: 0.5, local_r: 0.3, pred_err: 0.1 };
        let mut a = Brain::from_genome(&[1u8; 32]);
        let mut b = Brain::from_genome(&[2u8; 32]);
        a.sense(s);
        b.sense(s);
        let (aa, _) = a.forward(0.0, 0.0);
        let (bb, _) = b.forward(0.0, 0.0);
        assert_ne!(aa, bb);
    }

    #[test]
    fn cost_grows_with_output_magnitude() {
        let mut br = Brain::from_genome(&[3u8; 32]);
        br.sense(Sense { e_dev: 1.0, ..Default::default() });
        let (a, cost) = br.forward(0.01, 0.1);
        let out_abs: f64 = a.iter().map(|v| v.abs()).sum();
        assert!((cost - (0.01 + 0.1 * out_abs)).abs() < 1e-12);
    }

    #[test]
    fn quantized_to_1_256() {
        let mut br = Brain::from_genome(&[4u8; 32]);
        br.sense(Sense { e_dev: 0.5, damage: 0.3, ..Default::default() });
        let (a, _) = br.forward(0.0, 0.0);
        for v in a {
            let q = v * 256.0;
            assert!((q - q.round()).abs() < 1e-9, "not quantized: {v}");
            assert!(v.abs() <= 1.0);
        }
    }

    #[test]
    fn memory_is_content_specific() {
        let mut br = Brain::from_genome(&[5u8; 32]);
        br.write_trace([1.0, 0.0, 0.0, 0.0], 1.0);
        br.write_trace([0.0, 1.0, 0.0, 0.0], -1.0);
        // 线索匹配第一条 ⇒ 正效价
        let r1 = br.read_mem([1.0, 0.0, 0.0, 0.0]);
        // 线索匹配第二条 ⇒ 负效价
        let r2 = br.read_mem([0.0, 1.0, 0.0, 0.0]);
        assert!(r1 > 0.5, "r1={r1}");
        assert!(r2 < -0.5, "r2={r2}");
        // 线索不匹配任何 ⇒ 0
        let r3 = br.read_mem([0.0, 0.0, 1.0, 0.0]);
        assert!(r3.abs() < 1e-9, "r3={r3}");
    }

    #[test]
    fn memory_evicts_weakest() {
        let mut br = Brain::from_genome(&[6u8; 32]);
        for i in 0..K_MEM + 3 {
            let mut c = [0.0; C_DIM];
            c[0] = i as f64;
            br.write_trace(c, if i == 0 { 0.01 } else { 1.0 });
        }
        assert_eq!(br.mem.len(), K_MEM);
        // 最弱的（valence 0.01）应被淘汰
        assert!(br.mem.iter().all(|t| (t.valence - 0.01).abs() > 1e-9));
    }

    #[test]
    fn delay_queue_holds_10_ticks() {
        let mut br = Brain::from_genome(&[7u8; 32]);
        for i in 0..10 {
            br.sense(Sense { e_dev: i as f64, ..Default::default() });
        }
        // 快通道：最新（9）
        assert!((br.fast[0].e_dev - 9.0).abs() < 1e-9);
        // 慢通道第 0 位：10 tick 前（第一个写入后又被推了 9 次 ⇒ 是 i=0 的那次）
        assert!((br.slow[0].e_dev - 0.0).abs() < 1e-9, "slow[0]={}", br.slow[0].e_dev);
    }
}
