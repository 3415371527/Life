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
#[derive(Debug, Clone)]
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
    pub fn characterize(&self, genome: &Genome) -> [f64; 2] {
        let x = [genome.metabolism_decay_raw, genome.instinct_threshold_raw];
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
}

/// 行为空间 MAP-Elites：按神经网络表征的行为 niche 归档，每格保留最优（fitness 最高）。
#[derive(Debug, Clone)]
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

    /// 某行为 niche 的最优 fitness。
    pub fn fitness_at(&self, niche: (i64, i64)) -> Option<u64> {
        self.cells.get(&niche).map(|(_, f)| *f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
