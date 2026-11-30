//! cellflesh-types —— substrate 可见的类型（K0b 钉死）。
//!
//! 只有局部信息：Genome / CellState / Neighborhood / CellBalance / Offspring。
//! 本 crate **零依赖**（尤其不依赖 harness），是 substrate 唯一可见的世界。

/// 一个格的局部态（K0b 钉死）：Empty / Type0..Type3，无字段。
/// L2：4 细胞类型（Type0–3）+ 1 空（Empty）= 5 变体。
/// 能量与基因组是 harness 侧全局状态，substrate 只通过 `CellBalance` / `&Genome` 拿到。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellState {
    Empty,
    Type0,
    Type1,
    Type2,
    Type3,
    /// L3 尸体（惰性占据者）：死细胞留下的结构，占格子但不代谢、不复制、不储能。
    Corpse,
}

impl CellState {
    /// 是否**占格子**（非 Empty，含尸体）。`conserved`/`replicate` occupied/`first_empty_neighbor` 用这个。
    pub fn is_structure(&self) -> bool {
        *self != CellState::Empty
    }

    /// 是否**活细胞**（仅 Type0–3，不含尸体）。注射/代谢/type_counts 用这个。
    pub fn is_alive(&self) -> bool {
        matches!(*self, CellState::Type0 | CellState::Type1 | CellState::Type2 | CellState::Type3)
    }

    /// 是否空。
    pub fn is_empty(&self) -> bool {
        *self == CellState::Empty
    }

    /// 类型索引（0..3）。Empty / Corpse 非法 → panic（substrate 只对活细胞调用）。
    pub fn type_index(&self) -> u8 {
        match *self {
            CellState::Type0 => 0,
            CellState::Type1 => 1,
            CellState::Type2 => 2,
            CellState::Type3 => 3,
            CellState::Empty => panic!("Empty 无类型索引"),
            CellState::Corpse => panic!("Corpse 无类型索引"),
        }
    }

    /// 由类型索引（低 2 bit，0..3）构造。
    pub fn from_type_index(i: u8) -> CellState {
        match i & 0b11 {
            0 => CellState::Type0,
            1 => CellState::Type1,
            2 => CellState::Type2,
            _ => CellState::Type3,
        }
    }
}

/// 基因组 = 定长 128 bit（L0 是 64 bit，gate2 扩到 [u8;16] 承载形态素基因）。
/// 前 8 字节与 L0/L1/L2 逐位兼容；后 8 字节是 gate2 形态素基因。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Genome(pub [u8; 16]);

/// 基因编码固定常量（**非自由参数**，不进入 Params、不扫描）。
pub const MAX_THRESHOLD: f64 = 10.0;
/// 复制成本 = 0.1 单位结构能（子代结构在守恒量里 +0.1，由父代能量支付）。
/// 与代谢率（≤0.5）同量级，让平衡能量（≈m）能到复制阈值，恢复出生-死亡周转（codex 终审 ④）。
pub const REPLICATION_COST: f64 = 0.1;
/// 密度依赖选择系数：复制门槛随局部占用（4 邻格里的结构数）线性放大。
/// 0 = 关闭（codex 实测：0.5 会把复制门槛抬到平衡能量之上，抑制复制、破坏中性漂变）。
/// 有限池（INJECT_TOTAL）已提供密度依赖（承载量），此系数冗余。
pub const DENSITY_COST: f64 = 0.0;

/// 运行时 DENSITY_COST 覆盖（换法 2 候选 E 扫描；默认 0.0 = 现状关闭）。
/// 供 pilot 扫「密度依赖加强」用；正式实验仍用 const DENSITY_COST。
static DENSITY_COST_BITS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0.0f64.to_bits());

pub fn set_density_cost(v: f64) {
    DENSITY_COST_BITS.store(v.to_bits(), std::sync::atomic::Ordering::Relaxed);
}

pub fn density_cost() -> f64 {
    f64::from_bits(DENSITY_COST_BITS.load(std::sync::atomic::Ordering::Relaxed))
}
/// 代谢率基因上限（byte 5 映射到 [0, METABOLIC_MAX]）。
pub const METABOLIC_MAX: f64 = 0.5;
/// gate2 最适激活子浓度 `u_opt` 的编码下界（byte 8+i 映射到 [U_OPT_MIN, U_OPT_MAX]）。
/// **相对场均值的偏移**（harness 把 `u_local − field_mean` 传给 substrate，见 tick_world_coupled），
/// 让门控对「分泌抬升稳态均值」鲁棒（codex gate2 复审：绝对窗在平场下是刀口，1.00 vs 1.01 就灭绝一型）。
/// 分裂点 = 0（场均值）；Type0 偏负（间隙）、Type1 偏正（斑点）。
pub const U_OPT_MIN: f64 = -0.5;
/// gate2 最适激活子浓度 `u_opt` 的编码上界。
pub const U_OPT_MAX: f64 = 0.5;

impl Genome {
    /// 复制阈值：前 4 字节（大端 u32）→ [0, MAX_THRESHOLD]。
    pub fn replicate_threshold(&self) -> f64 {
        let hi = ((self.0[0] as u32) << 24)
            | ((self.0[1] as u32) << 16)
            | ((self.0[2] as u32) << 8)
            | (self.0[3] as u32);
        (hi as f64 / u32::MAX as f64) * MAX_THRESHOLD
    }

    /// 全 128 bit 作为比较键。
    pub fn bits(&self) -> u128 {
        u128::from_be_bytes(self.0)
    }

    /// 由阈值构造基因组（harness 侧播种 / 测试用）。带复制能力标志位 + 默认代谢率。
    pub fn from_threshold(t: f64) -> Self {
        let mut g = Self::from_threshold_metabolic(t, 0.05);
        g.0[4] = 0x01; // 复制能力标志位（byte 4 bit 0）
        g
    }

    /// 由阈值 + 代谢率构造基因组（L1 独立 fitness 轴：低代谢=更适）。
    pub fn from_threshold_metabolic(t: f64, metabolic: f64) -> Self {
        let t = t.clamp(0.0, MAX_THRESHOLD);
        let hi = (t / MAX_THRESHOLD * u32::MAX as f64).round() as u32;
        let m = (metabolic.clamp(0.0, METABOLIC_MAX) / METABOLIC_MAX * 255.0).round() as u8;
        let mut g = [0u8; 16];
        g[0] = (hi >> 24) as u8;
        g[1] = (hi >> 16) as u8;
        g[2] = (hi >> 8) as u8;
        g[3] = hi as u8;
        g[4] = 0x01; // 复制能力标志位（byte 4 bit 0）；bit1（形态素门控）默认 0 = 关
        g[5] = m; // 代谢率基因
        Genome(g)
    }

    /// 由阈值 + 代谢率 + 分化表 + 种子类型构造（L2）。
    /// 在 from_threshold_metabolic 基础上：g[6] = diff_table（分化表）、g[7] = seed_type & 0b11（种子初始类型）。
    pub fn from_threshold_metabolic_diff(t: f64, metabolic: f64, diff_table: u8, seed_type: u8) -> Self {
        let mut g = Self::from_threshold_metabolic(t, metabolic);
        g.0[6] = diff_table;
        g.0[7] = seed_type & 0b11;
        g
    }

    /// gate2 构造：阈值 + 代谢率 + 分化表 + 种子类型 + 每类型最适 u（`u_opts[4]`）。
    /// 置 byte4 bit1 = 形态素门控使能。`u_opts` 每项 clamp 到 [U_OPT_MIN, U_OPT_MAX]。
    pub fn from_morphogen(t: f64, metabolic: f64, diff_table: u8, seed_type: u8, u_opts: [f64; 4]) -> Self {
        let mut g = Self::from_threshold_metabolic_diff(t, metabolic, diff_table, seed_type);
        g.0[4] |= 0x02; // 形态素门控使能（byte 4 bit 1）
        for (i, uo) in u_opts.iter().enumerate() {
            let c = uo.clamp(U_OPT_MIN, U_OPT_MAX);
            let b = ((c - U_OPT_MIN) / (U_OPT_MAX - U_OPT_MIN) * 255.0).round() as u8;
            g.0[8 + i] = b;
        }
        g
    }

    /// 复制能力标志位（byte 4 bit 0）。=0 时 substrate 的 replicate 恒返回 None（只衰变）。
    pub fn can_replicate(&self) -> bool {
        self.0[4] & 0x01 != 0
    }

    /// 形态素门控使能（byte 4 bit 1）。off = L1/L2 行为（replicate 不读 env）；on = gate2 门控。
    pub fn morphogen_gating_enabled(&self) -> bool {
        self.0[4] & 0x02 != 0
    }

    /// 代谢率基因（byte 5，**独立于复制阈值**，B3 裁决）：[0, METABOLIC_MAX]。
    /// 低代谢率 = 更省能量 = 更适。这是 L1 的独立 fitness 轴（不再与复制阈值同源）。
    pub fn metabolic_rate(&self) -> f64 {
        (self.0[5] as f64 / 255.0) * METABOLIC_MAX
    }

    /// 类型 `type_index`（0..3）的最适激活子浓度 `u_opt`（byte 8+i → [U_OPT_MIN, U_OPT_MAX]）。
    pub fn u_opt(&self, type_index: u8) -> f64 {
        let b = self.0[8 + (type_index as usize & 0b11)];
        U_OPT_MIN + (b as f64 / 255.0) * (U_OPT_MAX - U_OPT_MIN)
    }

    /// 分泌符号基因 `s_gene`（byte 12，换法 2「分泌符号基因化」）：[−1, +1]。
    /// >0 = 符号对齐（分泌方向 = 偏好方向）；<0 = 反号；≈0（byte12=128）= 中性/对称。
    pub fn s_gene(&self) -> f64 {
        -1.0 + (self.0[12] as f64 / 255.0) * 2.0
    }

    /// 非复制者（K5 控制臂）：标志位 off，无论能量多少都不复制、只衰变。
    pub fn non_replicating() -> Self {
        Genome([0u8; 16])
    }
}

/// Hamming 距离（不同 bit 数），用于 quasispecies 聚类。128 bit。
pub fn hamming(a: &Genome, b: &Genome) -> u32 {
    (a.bits() ^ b.bits()).count_ones()
}

/// 4 邻居快照（按值拷贝，substrate 可见；不含邻居能量/基因组 —— K0b 信息隔离）。
#[derive(Clone, Copy, Debug)]
pub struct Neighborhood {
    pub n: CellState,
    pub s: CellState,
    pub e: CellState,
    pub w: CellState,
}

/// 本格能量余额（密封 newtype，只装一个数）。
#[derive(Clone, Copy, Debug)]
pub struct CellBalance(pub f64);

/// L3 形态素环境（局部 activator/inhibitor 浓度）。substrate 只感知**局部**配体，
/// 邻居梯度由 harness 用 Laplacian 算（与能量扩散同构）。
#[derive(Clone, Copy, Debug)]
pub struct MorphogenEnv {
    pub u_local: f64,
    pub v_local: f64,
}

/// 子代（substrate 决定「要复制」，harness 负责真正放置 + 施加辐射突变）。
/// L2：带出生类型（differentiate 据父代类型 + 分化表算出）。
#[derive(Clone, Debug)]
pub struct Offspring {
    pub genome: Genome,
    pub state: CellState,
}

/// 表型键（K6 遗传性 + Tier1 增长测量）：**全性状**打包。
/// 覆盖复制阈值 4bit + 代谢率 4bit + 复制标志 1bit + 4×u_opt 2bit = 17 bit（i32 容纳）。
/// gate2 重校：加形态素 u_opt（128 bit 基因组配 17 bit 键必有碰撞——键只用于「低 μ 下表型一致」与
/// 排序，碰撞无害；精确区分用 `hamming`（128 bit），两者口径分开，见 codex gate2 审 ①）。
pub fn phenotype_key(genome: &Genome) -> i32 {
    let t = (genome.replicate_threshold().max(REPLICATION_COST) / MAX_THRESHOLD * 15.0).round() as i32;
    let m = (genome.metabolic_rate() / METABOLIC_MAX * 15.0).round() as i32;
    let r = genome.can_replicate() as i32;
    let mut u_bits = 0i32;
    for i in 0..4u8 {
        let u = ((genome.u_opt(i) - U_OPT_MIN) / (U_OPT_MAX - U_OPT_MIN) * 3.0).round() as i32;
        u_bits |= u << (2 * i as i32);
    }
    (t << 13) | (m << 9) | (r << 8) | u_bits
}

#[cfg(test)]
mod tests {
    use super::*;

    /// K0b：CellState 是纯枚举（无字段）；能量/基因组不在 substrate 可见类型里。
    #[test]
    fn k0b_cellstate_是纯枚举() {
        let _ = CellState::Empty;
        let _ = CellState::Type0;
        let _ = CellState::Type1;
        let _ = CellState::Type2;
        let _ = CellState::Type3;
    }

    /// 复制能力标志位：from_threshold 带标志位、non_replicating 不带。
    #[test]
    fn 复制能力标志位() {
        assert!(Genome::from_threshold(1.0).can_replicate());
        assert!(!Genome::non_replicating().can_replicate());
    }

    /// gate2：门控使能位。from_threshold（L1/L2）默认关，from_morphogen 开。
    #[test]
    fn 形态素门控使能位() {
        assert!(!Genome::from_threshold(1.0).morphogen_gating_enabled());
        assert!(!Genome::from_threshold_metabolic_diff(0.1, 0.0, 0xF9, 0).morphogen_gating_enabled());
        let gm = Genome::from_morphogen(0.1, 0.0, 0xF9, 0, [0.9, 1.1, 1.0, 1.0]);
        assert!(gm.morphogen_gating_enabled());
    }

    /// gate2：u_opt 编码往返（相对场均值的偏移）。−0.5→−0.5（下界）、0.5→0.5（上界）、0.0→≈0.0。
    #[test]
    fn u_opt_编码往返() {
        let gm = Genome::from_morphogen(0.1, 0.0, 0xF9, 0, [-0.5, 0.0, 0.5, -0.25]);
        assert!((gm.u_opt(0) - (-0.5)).abs() < 0.01);
        assert!(gm.u_opt(1).abs() < 0.01);
        assert!((gm.u_opt(2) - 0.5).abs() < 0.01);
        assert!((gm.u_opt(3) - (-0.25)).abs() < 0.01);
    }

    /// hamming 距离：同基因组 0，翻 1 bit 后 1。128 bit。
    #[test]
    fn hamming_距离() {
        let a = Genome::from_threshold(2.0);
        let mut b = a.clone();
        b.0[0] ^= 1 << 0;
        assert_eq!(hamming(&a, &b), 1);
        assert_eq!(hamming(&a, &a), 0);
    }

    /// phenotype_key 覆盖形态素 u_opt：u_opt 不同 → key 不同。
    #[test]
    fn phenotype_key_覆盖u_opt() {
        let a = Genome::from_morphogen(0.1, 0.0, 0xF9, 0, [-0.5, 0.0, 0.0, 0.0]);
        let b = Genome::from_morphogen(0.1, 0.0, 0xF9, 0, [0.5, 0.0, 0.0, 0.0]);
        assert_ne!(phenotype_key(&a), phenotype_key(&b));
        // L1/L2 基因组（[8..16]=0 → u_opt 全 U_OPT_MIN）与 gate2 门控基因组 key 不同。
        let l1 = Genome::from_threshold(0.1);
        assert_ne!(phenotype_key(&l1), phenotype_key(&a));
    }
}
