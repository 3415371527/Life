//! cellflesh-types —— substrate 可见的类型（K0b 钉死）。
//!
//! 只有局部信息：Genome / CellState / Neighborhood / CellBalance / Offspring。
//! 本 crate **零依赖**（尤其不依赖 harness），是 substrate 唯一可见的世界。

/// 一个格的局部态（K0b 钉死）：只有 Empty / Structure，无字段。
/// 能量与基因组是 harness 侧全局状态，substrate 只通过 `CellBalance` / `&Genome` 拿到。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellState {
    Empty,
    Structure,
}

/// 基因组 = 定长 64 bit（L0）。前 4 字节（大端 u32）编码复制阈值 [0, MAX_THRESHOLD]。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Genome(pub [u8; 8]);

/// 基因编码固定常量（**非自由参数**，不进入 Params、不扫描）。
pub const MAX_THRESHOLD: f64 = 10.0;
/// 复制成本 = 0.1 单位结构能（子代结构在守恒量里 +0.1，由父代能量支付）。
/// 与代谢率（≤0.5）同量级，让平衡能量（≈m）能到复制阈值，恢复出生-死亡周转（codex 终审 ④）。
pub const REPLICATION_COST: f64 = 0.1;
/// 密度依赖选择系数：复制门槛随局部占用（4 邻格里的结构数）线性放大。
pub const DENSITY_COST: f64 = 0.5;
/// 代谢率基因上限（byte 5 映射到 [0, METABOLIC_MAX]）。
pub const METABOLIC_MAX: f64 = 0.5;

impl Genome {
    /// 复制阈值：前 4 字节（大端 u32）→ [0, MAX_THRESHOLD]。
    pub fn replicate_threshold(&self) -> f64 {
        let hi = ((self.0[0] as u32) << 24)
            | ((self.0[1] as u32) << 16)
            | ((self.0[2] as u32) << 8)
            | (self.0[3] as u32);
        (hi as f64 / u32::MAX as f64) * MAX_THRESHOLD
    }

    /// 全 64 bit 作为比较键。
    pub fn bits(&self) -> u64 {
        u64::from_be_bytes(self.0)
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
        let mut g = [0u8; 8];
        g[0] = (hi >> 24) as u8;
        g[1] = (hi >> 16) as u8;
        g[2] = (hi >> 8) as u8;
        g[3] = hi as u8;
        g[4] = 0x01; // 复制能力标志位（byte 4 bit 0）
        g[5] = m; // 代谢率基因
        Genome(g)
    }

    /// 复制能力标志位（byte 4 bit 0）。=0 时 substrate 的 replicate 恒返回 None（只衰变）。
    pub fn can_replicate(&self) -> bool {
        self.0[4] & 0x01 != 0
    }

    /// 代谢率基因（byte 5，**独立于复制阈值**，B3 裁决）：[0, METABOLIC_MAX]。
    /// 低代谢率 = 更省能量 = 更适。这是 L1 的独立 fitness 轴（不再与复制阈值同源）。
    pub fn metabolic_rate(&self) -> f64 {
        (self.0[5] as f64 / 255.0) * METABOLIC_MAX
    }

    /// 非复制者（K5 控制臂）：标志位 off，无论能量多少都不复制、只衰变。
    pub fn non_replicating() -> Self {
        Genome([0u8; 8])
    }
}

/// Hamming 距离（不同 bit 数），用于 quasispecies 聚类。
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

/// 子代（substrate 决定「要复制」，harness 负责真正放置 + 施加辐射突变）。
#[derive(Clone, Debug)]
pub struct Offspring {
    pub genome: Genome,
}

/// 表型键（K6 遗传性）：**全性状**打包（阈值 4bit + 代谢率 4bit + 复制标志 1bit）。
/// 覆盖复制阈值、独立代谢基因、复制能力标志位（codex L1 审 ③：键不能只覆盖 threshold）。
pub fn phenotype_key(genome: &Genome) -> i32 {
    let t = (genome.replicate_threshold().max(REPLICATION_COST) / MAX_THRESHOLD * 15.0).round() as i32;
    let m = (genome.metabolic_rate() / METABOLIC_MAX * 15.0).round() as i32;
    let r = genome.can_replicate() as i32;
    (t << 5) | (m << 1) | r
}

#[cfg(test)]
mod tests {
    use super::*;

    /// K0b：CellState 是纯枚举（无字段）；能量/基因组不在 substrate 可见类型里。
    #[test]
    fn k0b_cellstate_是纯枚举() {
        let _ = CellState::Empty;
        let _ = CellState::Structure;
    }

    /// 复制能力标志位：from_threshold 带标志位、non_replicating 不带。
    #[test]
    fn 复制能力标志位() {
        assert!(Genome::from_threshold(1.0).can_replicate());
        assert!(!Genome::non_replicating().can_replicate());
    }

    /// hamming 距离：同基因组 0，翻 1 bit 后 1。
    #[test]
    fn hamming_距离() {
        let a = Genome::from_threshold(2.0);
        let mut b = a.clone();
        b.0[0] ^= 1 << 0;
        assert_eq!(hamming(&a, &b), 1);
        assert_eq!(hamming(&a, &a), 0);
    }
}
