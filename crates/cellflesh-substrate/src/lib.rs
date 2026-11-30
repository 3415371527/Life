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
    if state.is_structure() {
        let m = genome.metabolic_rate();
        if balance.0 < m {
            *state = CellState::Empty; // 饿死（结构能 + 残能由 harness 记账）
            balance.0 = 0.0;
        } else {
            balance.0 -= m; // 消费代谢
        }
    }
}

/// L2 发育（种子初始类型，byte7 bit0–1）。非占位（codex 三审「develop 空占位」修正）。
pub fn develop(genome: &Genome) -> CellState {
    CellState::from_type_index(genome.0[7] & 0b11)
}

/// 类型转移（L2 发育核心）：子代类型 = 分化表[父代类型]。
/// 纯函数：无位置/方向/Neighborhood 入参（位置无关）。
pub fn differentiate(genome: &Genome, parent: CellState) -> CellState {
    let i = parent.type_index();
    let e = (genome.0[6] >> (2 * i)) & 0b11;
    CellState::from_type_index(e)
}

/// L3 形态素分泌（gate2）：返回本格分泌 (u 分泌量, v 分泌量)。
/// **状态依赖 = 活细胞分泌、空/尸不分泌**（「细胞布局 → 源」），**对称**——所有类型分泌相同量，
/// 不做类型依赖分泌（codex gate2 审 ③：非对称分泌会让 Δu 由细胞自身分泌抬升，混淆「图案驱动」）。
/// 只分泌激活子 u；抑制剂源保持常数 b（Schakenberg 基底），最小手植。
pub const SECRETION_RATE: f64 = 0.02;

/// 运行时 SECRETION_RATE 覆盖（换法 2 隔离「密度-场耦合」真凶；默认 0.02）。0 = 场静态（gate1 纯场）。
static SECRETION_RATE_BITS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0.02f64.to_bits());

pub fn set_secretion_rate(v: f64) {
    SECRETION_RATE_BITS.store(v.to_bits(), std::sync::atomic::Ordering::Relaxed);
}

pub fn secretion_rate() -> f64 {
    f64::from_bits(SECRETION_RATE_BITS.load(std::sync::atomic::Ordering::Relaxed))
}

/// 类型依赖分泌耦合系数（换法 2 候选 3「保护者对抗自毁」）：`u_secretion = SECRETION_RATE + ACTIVE × u_opt[type]`。
/// 默认 0 = 对称分泌（gate2 现状）。gap 专才(u_opt<0)少分泌/相对汇、spot 专才(u_opt>0)多分泌。
static ACTIVE_BITS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0.0f64.to_bits());

pub fn set_active_coupling(v: f64) {
    ACTIVE_BITS.store(v.to_bits(), std::sync::atomic::Ordering::Relaxed);
}

pub fn active_coupling() -> f64 {
    f64::from_bits(ACTIVE_BITS.load(std::sync::atomic::Ordering::Relaxed))
}

pub fn secrete(state: &CellState, genome: &Genome, _env: &MorphogenEnv) -> (f64, f64) {
    if state.is_alive() {
        // 分泌符号基因化：ACTIVE × s_gene × u_opt。s_gene>0 对齐、<0 反号、≈0 对称。
        let u_sec = secretion_rate() + active_coupling() * genome.s_gene() * genome.u_opt(state.type_index());
        (u_sec, 0.0)
    } else {
        (0.0, 0.0)
    }
}

/// gate2 门控窗半宽：`|u_local − u_opt[type]| ≤ U_WIDTH` 才复制。
/// 值按耦合场 pilot 校准（场 u∈[0.586,1.556]，u*=1.0 分界；0.25 ≈ 半场幅），冻结。
pub const U_WIDTH: f64 = 0.25;

/// 复制决策（局部）：本格能量 ≥ max(阈值, 复制成本) × 密度因子 且相邻有空位 → Some(Offspring)。
/// 密度因子 = 1 + DENSITY_COST × (4 邻格里的结构数) —— 拥挤处需更高能量储备，密度依赖选择。
/// **无显式比较、无全局信息** —— 只有本格余额 + 4 邻居 + 自身基因组 + 自身类型 + 局部配体。
/// L2：子代出生类型 = differentiate(genome, parent)（非对称分裂，父代类型不变）。
/// gate2：`env` 是局部形态素浓度；门控使能时追加 `|u_local − u_opt[type]| ≤ U_WIDTH` 才复制。
/// 门控 off（L1/L2）不读 env（向后兼容，`env` 传什么值都无影响）。
pub fn replicate(
    parent: CellState,
    genome: &Genome,
    nb: &Neighborhood,
    balance: &CellBalance,
    env: &MorphogenEnv,
) -> Option<Offspring> {
    if !genome.can_replicate() {
        return None; // 复制能力标志位 off → 只衰变（K5 非复制者）。
    }
    // gate2 形态素门控：门控使能且局部 u 偏离该类型最适 u 超窗 → 禁止复制。
    if genome.morphogen_gating_enabled() {
        let u_opt = genome.u_opt(parent.type_index());
        if (env.u_local - u_opt).abs() > U_WIDTH {
            return None;
        }
    }
    let occupied = (nb.n.is_structure()) as u32
        + (nb.s.is_structure()) as u32
        + (nb.e.is_structure()) as u32
        + (nb.w.is_structure()) as u32;
    let has_empty = occupied < 4;
    // 复制成本 = 0.1 结构能；门槛随局部密度线性放大（门槛是「储备要求」，实际仍只付 0.1 结构能）。
    let need = genome.replicate_threshold().max(REPLICATION_COST) * (1.0 + density_cost() * occupied as f64);
    if balance.0 >= need && has_empty {
        Some(Offspring { genome: genome.clone(), state: differentiate(genome, parent) })
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 中性形态素环境（门控 off 时 env 值无影响；门控 on 测试另传具体 u）。
    fn env() -> MorphogenEnv {
        MorphogenEnv { u_local: 0.0, v_local: 0.0 }
    }

    /// substrate 复制决策：能量够 + 相邻空 → Some；否则 None。无全局信息、无比较。
    #[test]
    fn substrate_复制决策_只靠本格余额和邻居() {
        let genome = Genome::from_threshold(5.0);
        let structure = CellState::Type0;
        let empty = CellState::Empty;
        let parent = CellState::Type0;

        let open = Neighborhood { n: empty, s: empty, e: empty, w: empty };
        assert!(replicate(parent, &genome, &open, &CellBalance(6.0), &env()).is_some());
        assert!(replicate(parent, &genome, &open, &CellBalance(4.0), &env()).is_none());

        let full = Neighborhood { n: structure, s: structure, e: structure, w: structure };
        assert!(replicate(parent, &genome, &full, &CellBalance(6.0), &env()).is_none());
    }

    /// DENSITY_COST=0：复制门槛不随局部占用膨胀（need = threshold，与 occ 无关）。
    #[test]
    fn 复制门槛不随占用膨胀() {
        let genome = Genome::from_threshold(2.0);
        let structure = CellState::Type0;
        let empty = CellState::Empty;
        let parent = CellState::Type0;

        let open = Neighborhood { n: empty, s: empty, e: empty, w: empty };
        assert!(replicate(parent, &genome, &open, &CellBalance(2.0), &env()).is_some());

        // 2 占用邻居时门槛仍是 2.0（不膨胀）。
        let mid = Neighborhood { n: structure, s: structure, e: empty, w: empty };
        assert!(replicate(parent, &genome, &mid, &CellBalance(2.0), &env()).is_some());
    }

    /// 复制成本下限：阈值 < REPLICATION_COST 时，仍需 ≥ REPLICATION_COST 才能组装子代结构。
    #[test]
    fn 复制成本_阈值低于成本时按成本结算() {
        let genome = Genome::from_threshold(0.05); // 阈值 0.05 < 成本 0.1
        let nb = Neighborhood { n: CellState::Empty, s: CellState::Empty, e: CellState::Empty, w: CellState::Empty };
        assert!(replicate(CellState::Type0, &genome, &nb, &CellBalance(0.1), &env()).is_some());
        assert!(replicate(CellState::Type0, &genome, &nb, &CellBalance(0.08), &env()).is_none());
    }

    /// K5 快速机制测试：非复制者（标志位 off）即使高能量也恒不复制。
    #[test]
    fn k5_非复制者标志位_恒不复制() {
        let non = Genome::non_replicating();
        let rep = Genome::from_threshold(1.0);
        let nb = Neighborhood { n: CellState::Empty, s: CellState::Empty, e: CellState::Empty, w: CellState::Empty };
        assert!(replicate(CellState::Type0, &non, &nb, &CellBalance(100.0), &env()).is_none());
        assert!(replicate(CellState::Type0, &rep, &nb, &CellBalance(100.0), &env()).is_some());
    }

    /// C4 检验①：differentiate 全 4 条目（G_diff=0xF9、G_ko=0xE4、G_alt=0xC3）。
    #[test]
    fn c4_分化表_类型转移正确() {
        let g_diff = Genome::from_threshold_metabolic_diff(0.1, 0.0, 0xF9, 0);
        assert_eq!(differentiate(&g_diff, CellState::Type0), CellState::Type1);
        assert_eq!(differentiate(&g_diff, CellState::Type1), CellState::Type2);
        assert_eq!(differentiate(&g_diff, CellState::Type2), CellState::Type3);
        assert_eq!(differentiate(&g_diff, CellState::Type3), CellState::Type3);

        let g_ko = Genome::from_threshold_metabolic_diff(0.1, 0.0, 0xE4, 0);
        assert_eq!(differentiate(&g_ko, CellState::Type0), CellState::Type0);
        assert_eq!(differentiate(&g_ko, CellState::Type1), CellState::Type1);
        assert_eq!(differentiate(&g_ko, CellState::Type2), CellState::Type2);
        assert_eq!(differentiate(&g_ko, CellState::Type3), CellState::Type3);

        let g_alt = Genome::from_threshold_metabolic_diff(0.1, 0.0, 0xC3, 0);
        assert_eq!(differentiate(&g_alt, CellState::Type0), CellState::Type3);
        assert_eq!(differentiate(&g_alt, CellState::Type1), CellState::Type0);
    }

    /// L3：尸体邻居算占用（is_structure 含 Corpse），4 尸包围 → 不能复制（纯涌现，无显式耦合）。
    #[test]
    fn 尸体邻居算占用_阻碍复制() {
        let genome = Genome::from_threshold(5.0);
        let corpse = CellState::Corpse;
        let full = Neighborhood { n: corpse, s: corpse, e: corpse, w: corpse };
        assert!(replicate(CellState::Type0, &genome, &full, &CellBalance(6.0), &env()).is_none());
    }

    /// develop：种子初始类型 = byte7 & 0b11。
    #[test]
    fn develop_种子类型取byte7() {
        assert_eq!(develop(&Genome::from_threshold_metabolic_diff(0.1, 0.0, 0xF9, 0)), CellState::Type0);
        assert_eq!(develop(&Genome::from_threshold_metabolic_diff(0.1, 0.0, 0xF9, 3)), CellState::Type3);
    }

    // ============ gate2 形态素（状态依赖分泌 + 复制门控）============

    /// 状态依赖分泌（对称）：活细胞分泌 (SECRETION_RATE, 0)，空/尸不分泌。
    #[test]
    fn gate2_状态依赖分泌_活细胞分泌空尸不分泌() {
        let g = Genome::from_threshold(1.0);
        let e = MorphogenEnv { u_local: 1.0, v_local: 0.9 };
        assert_eq!(secrete(&CellState::Type0, &g, &e), (SECRETION_RATE, 0.0));
        assert_eq!(secrete(&CellState::Type3, &g, &e), (SECRETION_RATE, 0.0));
        assert_eq!(secrete(&CellState::Empty, &g, &e), (0.0, 0.0));
        assert_eq!(secrete(&CellState::Corpse, &g, &e), (0.0, 0.0));
    }

    /// gate2 门控：门控 ON 时，u_local 在窗内才复制、窗外禁止；门控 OFF 不读 env。
    /// u_opt 是「相对场均值的偏移」（harness 传 u_local−field_mean）。
    #[test]
    fn gate2_复制门控_窗内复制窗外禁() {
        // Type0 最适 u 偏移 −0.25，U_WIDTH=0.25 → 窗 [−0.5, 0.0]。
        let gm = Genome::from_morphogen(0.1, 0.0, 0xF9, 0, [-0.25, 0.25, 0.0, 0.0]);
        let open = Neighborhood { n: CellState::Empty, s: CellState::Empty, e: CellState::Empty, w: CellState::Empty };
        let bal = CellBalance(10.0);
        // 窗内（u=−0.25）→ Some；窗外（u=+0.5）→ None。
        let in_win = MorphogenEnv { u_local: -0.25, v_local: 0.0 };
        let out_win = MorphogenEnv { u_local: 0.5, v_local: 0.0 };
        assert!(replicate(CellState::Type0, &gm, &open, &bal, &in_win).is_some());
        assert!(replicate(CellState::Type0, &gm, &open, &bal, &out_win).is_none());

        // 门控 OFF（L1/L2 基因组）：窗外也复制（env 无影响）。
        let g1 = Genome::from_threshold(0.1);
        assert!(replicate(CellState::Type0, &g1, &open, &bal, &out_win).is_some());
    }
}
