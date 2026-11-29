//! cellflesh-substrate —— 「生命」（进化），只依赖 `cellflesh-types`。
//!
//! 三个签名（PREREGISTRATION v8 §2）：tick / replicate / develop。
//! **拿不到 Grid/Ledger/Params**（类型级能力白名单，K0a）。
//!
//! # K0a 编译期保证（compile_fail doctest）
//!
//! substrate 里 `use cellflesh_harness::Grid` 必须编译失败（substrate 的 Cargo.toml 不依赖 harness）：
//!
//! ```compile_fail
//! use cellflesh_harness::Grid; // 必须报「unresolved import / can't find crate」
//! ```

use cellflesh_types::*;

/// 局部代谢 tick（B3 裁决：代谢归 substrate，由**独立代谢基因**驱动，因果闭包）。
/// 结构格每 tick 消费 `genome.metabolic_rate()` 能量；不足则饿死（state → Empty、balance → 0）。
/// 账本（废热/饿死释放的结构能）由 harness 据 balance 差值与 state 变化记录，substrate 不碰全局。
pub fn tick(state: &mut CellState, genome: &Genome, _nb: &Neighborhood, balance: &mut CellBalance) {
    if *state == CellState::Structure {
        let m = genome.metabolic_rate();
        if balance.0 < m {
            *state = CellState::Empty; // 饿死（结构能 + 残能由 harness 记账）
            balance.0 = 0.0;
        } else {
            balance.0 -= m; // 消费代谢
        }
    }
}

/// L2 发育（占位）：单种子按基因规则长成多细胞体。**A2 裁决：真发育归 L2**，
/// 需要扩展 CellState（≥2 种可区分结构类型），L1 只闭合 基因+代谢+复制（3 边环）。
pub fn develop(_genome: &Genome, _state: &mut CellState) {}

/// 复制决策（局部）：本格能量 ≥ max(阈值, 复制成本) × 密度因子 且相邻有空位 → Some(Offspring)。
/// 密度因子 = 1 + DENSITY_COST × (4 邻格里的结构数) —— 拥挤处需更高能量储备，密度依赖选择。
/// **无显式比较、无全局信息** —— 只有本格余额 + 4 邻居 + 自身基因组。
pub fn replicate(genome: &Genome, nb: &Neighborhood, balance: &CellBalance) -> Option<Offspring> {
    if !genome.can_replicate() {
        return None; // 复制能力标志位 off → 只衰变（K5 非复制者）。
    }
    let occupied = (nb.n == CellState::Structure) as u32
        + (nb.s == CellState::Structure) as u32
        + (nb.e == CellState::Structure) as u32
        + (nb.w == CellState::Structure) as u32;
    let has_empty = occupied < 4;
    // 复制成本 = 1 结构能；门槛随局部密度线性放大（门槛是「储备要求」，实际仍只付 1.0 结构能）。
    let need = genome.replicate_threshold().max(REPLICATION_COST) * (1.0 + DENSITY_COST * occupied as f64);
    if balance.0 >= need && has_empty {
        Some(Offspring { genome: genome.clone() })
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// substrate 复制决策：能量够 + 相邻空 → Some；否则 None。无全局信息、无比较。
    #[test]
    fn substrate_复制决策_只靠本格余额和邻居() {
        let genome = Genome::from_threshold(5.0);
        let structure = CellState::Structure;
        let empty = CellState::Empty;

        let open = Neighborhood { n: empty, s: empty, e: empty, w: empty };
        assert!(replicate(&genome, &open, &CellBalance(6.0)).is_some());
        assert!(replicate(&genome, &open, &CellBalance(4.0)).is_none());

        let full = Neighborhood { n: structure, s: structure, e: structure, w: structure };
        assert!(replicate(&genome, &full, &CellBalance(6.0)).is_none());
    }

    /// 密度依赖选择：占用邻居越多，复制门槛越高。
    #[test]
    fn 密度依赖_拥挤处门槛更高() {
        let genome = Genome::from_threshold(2.0);
        let structure = CellState::Structure;
        let empty = CellState::Empty;

        let open = Neighborhood { n: empty, s: empty, e: empty, w: empty };
        assert!(replicate(&genome, &open, &CellBalance(2.0)).is_some());

        let mid = Neighborhood { n: structure, s: structure, e: empty, w: empty };
        assert!(replicate(&genome, &mid, &CellBalance(3.9)).is_none());
        assert!(replicate(&genome, &mid, &CellBalance(4.0)).is_some());
    }

    /// 复制成本下限：阈值 < REPLICATION_COST 时，仍需 ≥ REPLICATION_COST 才能组装子代结构。
    #[test]
    fn 复制成本_阈值低于成本时按成本结算() {
        let genome = Genome::from_threshold(0.05); // 阈值 0.05 < 成本 0.1
        let nb = Neighborhood { n: CellState::Empty, s: CellState::Empty, e: CellState::Empty, w: CellState::Empty };
        assert!(replicate(&genome, &nb, &CellBalance(0.1)).is_some());
        assert!(replicate(&genome, &nb, &CellBalance(0.08)).is_none());
    }

    /// K5 快速机制测试：非复制者（标志位 off）即使高能量也恒不复制。
    #[test]
    fn k5_非复制者标志位_恒不复制() {
        let non = Genome::non_replicating();
        let rep = Genome::from_threshold(1.0);
        let nb = Neighborhood { n: CellState::Empty, s: CellState::Empty, e: CellState::Empty, w: CellState::Empty };
        assert!(replicate(&non, &nb, &CellBalance(100.0)).is_none());
        assert!(replicate(&rep, &nb, &CellBalance(100.0)).is_some());
    }
}
