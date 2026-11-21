//! 行为表征（behavior）：用**神经网络**把基因型映射到行为空间，供 MAP-Elites/POET 归档。
//!
//! 传统 MAP-Elites 用**手工特征**描述行为（如"探索频率/进食频率"）；这里用**前馈神经网络**
//! （随机特征映射）把基因组非线性投影到低维行为空间，归档/新颖度在**行为空间**计算，
//! 而非原始基因空间——体现"行为 ≠ 基因"的独立性。
//!
//! 结构：2（基因）→ 4（tanh 隐藏）→ 2（行为）。随机初始化（随机特征映射），
//! 未端到端训练——这是"神经网络表征行为空间"的最小真实形式。

use std::collections::HashMap;

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use crate::evolve::Genome;

/// 行为表征网络：基因型 → 行为向量（2 维，tanh 归一化到 [-1, 1]）。
#[derive(Debug, Clone, PartialEq)]
pub struct BehaviorNet {
    w1: [[f64; 2]; 4],
    b1: [f64; 4],
    w2: [[f64; 4]; 2],
    b2: [f64; 2],
}

impl BehaviorNet {
    /// 随机初始化（固定 seed 可复现）。
    pub fn random(seed: u64) -> Self {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut w1 = [[0.0; 2]; 4];
        let mut b1 = [0.0; 4];
        let mut w2 = [[0.0; 4]; 2];
        let mut b2 = [0.0; 2];
        for i in 0..4 {
            for j in 0..2 {
                w1[i][j] = rng.gen_range(-1.0..=1.0);
            }
            b1[i] = rng.gen_range(-1.0..=1.0);
        }
        for i in 0..2 {
            for j in 0..4 {
                w2[i][j] = rng.gen_range(-1.0..=1.0);
            }
            b2[i] = rng.gen_range(-1.0..=1.0);
        }
        Self { w1, b1, w2, b2 }
    }

    /// 前向传播：基因组 → 行为向量（2 维，tanh 归一化）。
    /// 输入先归一化（decay/5、threshold/25），让两个维度同尺度，网络对两者都敏感。
    pub fn characterize(&self, genome: &Genome) -> [f64; 2] {
        let x = [
            genome.metabolism_decay_raw / 5.0,
            genome.instinct_threshold_raw / 25.0,
        ];
        // 隐藏层：z = tanh(W1 x + b1)。
        let mut h = [0.0; 4];
        for i in 0..4 {
            let mut z = self.b1[i];
            for j in 0..2 {
                z += self.w1[i][j] * x[j];
            }
            h[i] = z.tanh();
        }
        // 输出层：y = tanh(W2 h + b2)。
        let mut y = [0.0; 2];
        for i in 0..2 {
            let mut z = self.b2[i];
            for j in 0..4 {
                z += self.w2[i][j] * h[j];
            }
            y[i] = z.tanh();
        }
        y
    }

    /// 行为 niche：把连续行为向量离散化到格（每格 1/bins）。
    pub fn niche(&self, genome: &Genome, bins: f64) -> (i64, i64) {
        let b = self.characterize(genome);
        (
            (b[0] * bins).round() as i64,
            (b[1] * bins).round() as i64,
        )
    }

    /// 端到端训练一步：反向传播 + 梯度下降，最小化 MSE(characterize(genome), target)。
    /// 把行为表征网络从"随机特征映射"训练成"从基因到可观测行为的预测器"。
    pub fn train_step(&mut self, genome: &Genome, target: [f64; 2], lr: f64) {
        let x = [genome.metabolism_decay_raw, genome.instinct_threshold_raw];

        // 前向（保存中间值）。
        let mut z1 = [0.0; 4];
        let mut h = [0.0; 4];
        for i in 0..4 {
            let mut z = self.b1[i];
            for j in 0..2 {
                z += self.w1[i][j] * x[j];
            }
            z1[i] = z;
            h[i] = z.tanh();
        }
        let mut z2 = [0.0; 2];
        let mut y = [0.0; 2];
        for k in 0..2 {
            let mut z = self.b2[k];
            for i in 0..4 {
                z += self.w2[k][i] * h[i];
            }
            z2[k] = z;
            y[k] = z.tanh();
        }

        // 反向：dL/dz2 = (y - t) ⊙ tanh'(z2)，tanh' = 1 - tanh²。
        let mut dz2 = [0.0; 2];
        for k in 0..2 {
            dz2[k] = (y[k] - target[k]) * (1.0 - y[k] * y[k]);
        }
        // dL/dz1 = (W2ᵀ dz2) ⊙ tanh'(z1)。
        let mut dh = [0.0; 4];
        for i in 0..4 {
            let mut s = 0.0;
            for k in 0..2 {
                s += self.w2[k][i] * dz2[k];
            }
            dh[i] = s * (1.0 - h[i] * h[i]);
        }

        // 梯度下降更新。
        for k in 0..2 {
            self.b2[k] -= lr * dz2[k];
            for i in 0..4 {
                self.w2[k][i] -= lr * dz2[k] * h[i];
            }
        }
        for i in 0..4 {
            self.b1[i] -= lr * dh[i];
            for j in 0..2 {
                self.w1[i][j] -= lr * dh[i] * x[j];
            }
        }
    }

    /// 预测误差（MSE）对给定 (genome, target) 对。
    pub fn mse(&self, genome: &Genome, target: [f64; 2]) -> f64 {
        let y = self.characterize(genome);
        0.5 * ((y[0] - target[0]).powi(2) + (y[1] - target[1]).powi(2))
    }
}

/// 行为空间 MAP-Elites：按神经网络表征的行为 niche 归档，每格保留最优（fitness 最高）。
#[derive(Debug, Clone, PartialEq)]
pub struct BehaviorArchive {
    net: BehaviorNet,
    bins: f64,
    cells: HashMap<(i64, i64), (Genome, u64)>,
}

impl BehaviorArchive {
    pub fn new(seed: u64) -> Self {
        Self {
            net: BehaviorNet::random(seed),
            bins: 10.0,
            cells: HashMap::new(),
        }
    }

    pub fn len(&self) -> usize {
        self.cells.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    /// 归档：按行为 niche 分格，格空或 fitness 更高则替换（精英保留）。
    pub fn archive(&mut self, genome: Genome, fitness: u64) {
        let niche = self.net.niche(&genome, self.bins);
        match self.cells.get(&niche) {
            None => {
                self.cells.insert(niche, (genome, fitness));
            }
            Some((_, best_f)) if fitness > *best_f => {
                self.cells.insert(niche, (genome, fitness));
            }
            _ => {}
        }
    }

    /// 基因型的行为 niche（供外部按行为空间去重/归档）。
    pub fn niche_of(&self, genome: &Genome) -> (i64, i64) {
        self.net.niche(genome, self.bins)
    }

    /// 行为新颖度：解的行为表征到已归档行为的最近欧氏距离（越大越新颖）。
    /// 这是"行为空间的新颖度"（而非基因空间），供 POET 用行为表征引导新颖度选择。
    pub fn behavior_novelty(&self, genome: &Genome) -> f64 {
        let b = self.net.characterize(genome);
        self.cells
            .values()
            .map(|(g, _)| {
                let gb = self.net.characterize(g);
                ((b[0] - gb[0]).powi(2) + (b[1] - gb[1]).powi(2)).sqrt()
            })
            .fold(f64::INFINITY, f64::min)
    }

    /// 在线训练一步（转发给行为网络）：POET 演化时学习"基因 → 可观测行为"的映射。
    pub fn train_step(&mut self, genome: &Genome, target: [f64; 2], lr: f64) {
        self.net.train_step(genome, target, lr);
    }

    /// 行为网络的预测误差（MSE）对给定 (genome, target)。
    pub fn mse(&self, genome: &Genome, target: [f64; 2]) -> f64 {
        self.net.mse(genome, target)
    }

    /// 某行为 niche 的最优 fitness。
    pub fn fitness_at(&self, niche: (i64, i64)) -> Option<u64> {
        self.cells.get(&niche).map(|(_, f)| *f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ledger::test_funded;
    use crate::soma::{Action, Soma};

    /// 从真实模拟测量可观测行为（存活比例 + 进食比例），归一化到 [0,1]。
    fn measure_behavior(genome: &Genome, food: f64, max_ticks: u64) -> [f64; 2] {
        let pheno = genome.develop();
        let mut soma = Soma::new(50.0);
        soma.modulate_instinct(pheno.instinct_threshold);
        let mut ledger = test_funded(food);
        let mut survival = 0.0;
        let mut eat = 0.0;
        for _ in 0..max_ticks {
            if soma.is_dead() {
                break;
            }
            let mut tap = ledger.tap();
            let act = soma.metabolize(Action::Rest, pheno.metabolism_decay, &mut tap);
            if act == Action::Eat {
                eat += 1.0;
            }
            survival += 1.0;
        }
        [
            survival / max_ticks as f64,
            eat / max_ticks as f64,
        ]
    }

    /// 行为网络确定性：同 seed 复现相同的表征。
    #[test]
    fn behavior_net_is_deterministic() {
        let a = BehaviorNet::random(42);
        let b = BehaviorNet::random(42);
        let g = Genome::new(2.0, 20.0);
        assert_eq!(a.characterize(&g), b.characterize(&g));
    }

    /// 行为表征有界：tanh 输出在 [-1, 1]。
    #[test]
    fn behavior_characterization_is_bounded() {
        let net = BehaviorNet::random(7);
        let g = Genome::new(5.0, 25.0);
        let y = net.characterize(&g);
        for v in y {
            assert!((-1.0..=1.0).contains(&v), "行为表征越界：{}", v);
        }
    }

    /// 行为空间归档：多个基因组归档到多个行为 niche（多样性在行为空间，而非基因空间）。
    #[test]
    fn behavior_archive_archives_diverse_behaviors() {
        let mut archive = BehaviorArchive::new(42);
        for i in 0..20 {
            let g = Genome::new(1.0 + i as f64 * 0.5, 10.0 + i as f64);
            archive.archive(g, 100 + i);
        }
        assert!(
            archive.len() > 1,
            "行为归档应有多样性（多 niche），实际 {}",
            archive.len()
        );
    }

    /// 行为空间精英保留：同 niche 更高 fitness 替换旧的。
    #[test]
    fn behavior_archive_keeps_best_per_niche() {
        let mut archive = BehaviorArchive::new(42);
        let g = Genome::new(2.0, 20.0);
        archive.archive(g, 50);
        archive.archive(g, 90); // 同基因组 → 同 niche，fitness 更高 → 替换
        assert_eq!(archive.len(), 1);
        let niche = archive.net.niche(&g, 10.0);
        assert_eq!(archive.fitness_at(niche), Some(90));
    }

    /// 行为新颖度度量：已归档的基因组新颖度≈0，未归档的不同基因组新颖度>0。
    #[test]
    fn behavior_novelty_measures_distance() {
        let mut archive = BehaviorArchive::new(42);
        let g1 = Genome::new(1.0, 10.0);
        archive.archive(g1, 50);
        // 已归档 → 到自己的距离 0。
        assert!(archive.behavior_novelty(&g1) < 1e-9);
        // 不同基因组 → 正距离（新颖）。
        let g2 = Genome::new(3.0, 20.0);
        assert!(archive.behavior_novelty(&g2) > 0.0);
    }

    /// 端到端训练：网络从随机特征映射训练成"基因 → 可观测行为"的预测器，误差下降。
    #[test]
    fn behavior_net_learns_from_simulation() {
        let mut net = BehaviorNet::random(1);
        // 训练数据：基因组 → 真实行为（来自模拟）。
        let mut data = Vec::new();
        for i in 0..30 {
            let g = Genome::new(1.0 + (i % 6) as f64, 5.0 + (i % 5) as f64 * 5.0);
            let b = measure_behavior(&g, 200.0, 100);
            data.push((g, b));
        }

        let avg_mse = |net: &BehaviorNet| -> f64 {
            data.iter()
                .map(|(g, b)| net.mse(g, *b))
                .sum::<f64>()
                / data.len() as f64
        };

        let before = avg_mse(&net);
        for _ in 0..800 {
            for (g, b) in &data {
                net.train_step(g, *b, 0.1);
            }
        }
        let after = avg_mse(&net);

        assert!(
            after < before * 0.5,
            "训练应显著降低预测误差：{} -> {}",
            before,
            after
        );
    }
}
