//! 在线种群生态（population）：多个 organism 连续共存，共享有限食物，竞争、死亡、繁殖。
//!
//! 与 `evolve::generation`（代际：一次性评估 + 比例选择）的区别：这里是**在线生态**——
//! organism 同时存活、连续竞争共享食物，饿死的淘汰、存活的繁殖，体现"生命"的连续性与
//! 死亡驱动的自然选择（而非离散的代际替换）。
//!
//! 关键机制：
//! - **共享有限食物**：所有 organism 竞争同一份食物，强的（低代谢衰减）存活久，弱的饿死。
//! - **死亡驱动选择**：饿死的移除，存活的繁殖（遗传 + 变异），保持种群大小。
//! - **随机顺序**：每步打乱进食顺序，消除顺序偏差。

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use crate::evolve::{funded_ledger, Genome};
use crate::soma::{Action, Soma};

/// 在线种群：多个 genome 连续共存。
#[derive(Debug, Clone, PartialEq)]
pub struct Population {
    organisms: Vec<Genome>,
}

impl Population {
    /// 生成 n 个随机 genome（代谢衰减在 1..=5 均匀分布）。
    pub fn new(n: usize, seed: u64) -> Self {
        let mut rng = StdRng::seed_from_u64(seed);
        let organisms = (0..n)
            .map(|_| Genome::new(rng.gen_range(1.0..=5.0), rng.gen_range(5.0..=25.0)))
            .collect();
        Self { organisms }
    }

    pub fn size(&self) -> usize {
        self.organisms.len()
    }

    /// 平均代谢衰减（越低越"适应"——同样食物下存活更久）。
    pub fn average_decay(&self) -> f64 {
        self.organisms
            .iter()
            .map(|g| g.metabolism_decay_raw)
            .sum::<f64>()
            / self.organisms.len() as f64
    }

    /// 一步生态：共享食物竞争进食，饿死移除，存活者繁殖（遗传+变异）保持种群大小。
    /// 返回 (存活数, 本步种群是否非空)。
    pub fn step(&mut self, food_supply: f64, mutation_delta: f64, seed: u64) {
        if self.organisms.is_empty() {
            return;
        }
        let mut rng = StdRng::seed_from_u64(seed);

        // 1. 随机进食顺序（消除顺序偏差），共享食物账本竞争。
        let mut order: Vec<usize> = (0..self.organisms.len()).collect();
        for i in (1..order.len()).rev() {
            let j = rng.gen_range(0..=i);
            order.swap(i, j);
        }

        let mut ledger = funded_ledger(food_supply);
        let mut survivors: Vec<Genome> = Vec::new();
        for &idx in &order {
            let g = self.organisms[idx];
            let pheno = g.develop();
            let mut soma = Soma::new(50.0);
            soma.modulate_instinct(pheno.instinct_threshold);
            // 竞争进食：跑直到死或食物耗尽。低衰减者存活久。
            for _ in 0..300 {
                if soma.is_dead() {
                    break;
                }
                let mut tap = ledger.tap();
                soma.metabolize(Action::Rest, pheno.metabolism_decay, &mut tap);
            }
            if !soma.is_dead() {
                survivors.push(g);
            }
        }

        // 2. 存活者繁殖（遗传 + 变异），保持种群大小。全灭则种群灭绝。
        if survivors.is_empty() {
            self.organisms.clear();
            return;
        }
        let target = self.organisms.len();
        let mut next = Vec::new();
        let mut i = 0;
        while next.len() < target {
            let parent = survivors[i % survivors.len()];
            next.push(parent);
            next.push(parent.mutate(&mut rng, mutation_delta));
            i += 1;
        }
        next.truncate(target);
        self.organisms = next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 在线生态的自然选择：有限食物 + 竞争 + 死亡，平均代谢衰减下降（适应者存活）。
    #[test]
    fn population_evolves_lower_decay() {
        let mut pop = Population::new(40, 42);
        let initial_decay = pop.average_decay();
        for i in 0..30 {
            pop.step(800.0, 0.3, 1000 + i);
        }
        let final_decay = pop.average_decay();
        assert!(
            final_decay < initial_decay,
            "自然选择应降低平均衰减：{} -> {}",
            initial_decay,
            final_decay
        );
        assert!(!pop.organisms.is_empty(), "种群不应灭绝");
    }
}
