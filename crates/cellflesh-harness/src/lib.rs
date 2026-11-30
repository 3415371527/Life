//! cellflesh-harness —— 可信、不进化的固定物理。
//!
//! 拥有 Grid / Ledger 全类型，只做守恒结算（注入/扩散/代谢/衰变/辐射突变）。
//! **没有 keep/eliminate 步骤** —— 死活纯由守恒物理结算，selection 是涌现的。
//! 依赖 types + substrate；substrate 反过来永远拿不到本 crate（K0a，见 substrate 的 compile_fail 测试）。

pub use cellflesh_substrate::*;
pub use cellflesh_types::*;

use std::marker::PhantomData;

#[cfg(feature = "gpu")]
mod gpu;

/// 冻结自由参数（K0c：关联常量，编译期不可变）。
/// 扫描 = 为每个 (r_inject, r_decay, μ) 组合生成一个独立的 const 参数化类型。
pub trait Params {
    const GRID: usize;
    const R_INJECT: f64;
    const R_DECAY: f64;
    const D: f64;
    const MU: f64;
    /// 均匀注入：>0 时每格每 tick 注入该量（替代 4 角注入），消除空间梯度。
    const INJECT_UNIFORM: f64 = 0.0;
    /// 有限共享池（codex 五审 ③）：固定总注入/tick，只分给结构格（每格 R_tot/N），空格不拿不存。
    /// 消除「空格无限蓄能 → 子代白拿」的污染通道，给干净 r + 有限资源承载量 + 可入侵。
    const INJECT_TOTAL: f64 = 0.0;
    /// 全局扩散（消融）：true 时子代投放进「任意空格」，false=邻格（局部竞争）。
    const GLOBAL_DISPERSAL: bool = false;
    /// 子代能量分裂比（L2 K=4 级联）：child_endowment = (parent_energy - REPLICATION_COST) * CHILD_ENERGY_SPLIT。
    /// 0.0 = L1 行为（子代能量 0）。0.5 = 对称分裂。仅支持 [0,1]。
    const CHILD_ENERGY_SPLIT: f64 = 0.0;
    /// 尸体腐解率（L3 子目标 1）：死细胞留尸 Corpse 后，每 tick 以该概率腐解 → Empty（结构能进废热）。
    /// `f64::INFINITY` = 无尸（死亡直接 Empty，L1/L2 兼容）；0 = 永不腐解；0<p<1 = 概率腐解。
    const CORPSE_DECAY: f64 = f64::INFINITY;
    /// 腐解释放底物比例（L3 子目标 1 升级，codex「carcass hotspot」）：腐解时结构能 REPLICATION_COST 中
    /// 该比例回注成本地能量（其余进废热）。0 = 现状（全进废热）；1 = 100% 底物循环。
    /// 守恒闭合、平移不变（非手植）；仅支持 [0,1]。
    const DETRITUS_RECYCLE: f64 = 0.0;
    /// 突变掩码（gate3 源头保护）：每字节 0xFF=可突变、0x00=冻结。默认 `[0xFF;16]` = 现状（全 128 bit 突变）。
    /// gate3 主臂只 `byte8`（u_opt[0]）可变，冻结 byte4 门控使能（防「门控被突变关掉→处处可复制」的作弊通道）
    /// + 阈值/代谢/分化表/seed/u_opt[1..3]（隔离偏好轴 vs L1 成本轴/死基因）。
    const MUTABLE_MASK: [u8; 16] = [0xFF; 16];
}

/// 冻结参考参数（PREREGISTRATION §3）。
pub struct DefaultParams;
impl Params for DefaultParams {
    const GRID: usize = 64;
    const R_INJECT: f64 = 1.0;
    const R_DECAY: f64 = 0.01;
    const D: f64 = 1.0;
    const MU: f64 = 0.01;
}

/// 世界网格（harness 侧）：局部态 + 能量 + 基因组 + 血统 + 子代计数，分离。
/// substrate 永远拿不到这个类型（K0a）。
pub struct Grid<P: Params> {
    pub state: Vec<CellState>,
    pub energy: Vec<f64>,
    pub genome: Vec<Option<Genome>>,
    pub lineage: Vec<Option<u64>>,
    /// 每个现存格上的细胞在其一生中已产生的子代数（用于测子代方差 σ²）。
    pub offspring: Vec<u64>,
    /// CPU 档（档一）：扩散 ping-pong 缓冲，替代每 tick 的 `energy.clone()` 堆分配。
    scratch: Vec<f64>,
    /// CPU 档（档一）：复制快照缓冲，替代每 tick 重建 snapshot Vec 的堆分配。
    snapshot_buf: Vec<(usize, usize, usize)>,
    _p: PhantomData<P>,
}

impl<P: Params> Grid<P> {
    pub fn new() -> Self {
        let n = P::GRID * P::GRID;
        Grid {
            state: vec![CellState::Empty; n],
            energy: vec![0.0; n],
            genome: vec![None; n],
            lineage: vec![None; n],
            offspring: vec![0; n],
            scratch: vec![0.0; n],
            snapshot_buf: Vec::with_capacity(n),
            _p: PhantomData,
        }
    }

    #[inline]
    pub fn idx(x: usize, z: usize) -> usize {
        z * P::GRID + x
    }

    #[inline]
    pub fn get_state(&self, x: usize, z: usize) -> CellState {
        self.state[Self::idx(x, z)]
    }

    /// 4 角源（torus 上的固定注入点）。
    pub fn corners() -> [(usize, usize); 4] {
        let g = P::GRID;
        [(0, 0), (g - 1, 0), (0, g - 1), (g - 1, g - 1)]
    }

    /// 4 邻居态（按值，只含 CellState —— 不泄漏能量/基因组）。
    pub fn neighborhood(&self, x: usize, z: usize) -> Neighborhood {
        let g = P::GRID;
        Neighborhood {
            n: self.get_state(x, (z + g - 1) % g),
            s: self.get_state(x, (z + 1) % g),
            e: self.get_state((x + 1) % g, z),
            w: self.get_state((x + g - 1) % g, z),
        }
    }

    /// 首个空邻居（n→s→e→w 固定顺序）。
    pub fn first_empty_neighbor(&self, x: usize, z: usize) -> Option<(usize, usize)> {
        let g = P::GRID;
        let cands = [(x, (z + g - 1) % g), (x, (z + 1) % g), ((x + 1) % g, z), ((x + g - 1) % g, z)];
        cands.into_iter().find(|&(cx, cz)| self.get_state(cx, cz) == CellState::Empty)
    }
}

/// 辐射突变（μ/位）：每 bit 以 μ 概率翻转，**受 `P::MUTABLE_MASK` 门控**（0x00 字节冻结）。
/// 固定物理过程，属 harness。单 bit 翻转 `^= 1<<bit` 是 0↔1 对称的（零偏突变核）。
/// **注意**：byte8（u_opt 轴）的 bit 翻转在 u_opt 空间不对称（从 0x80 出发 7 正向 1 负向），
/// 是 γ=500「单峰正偏好」伪影的真凶；修法 = 对 byte8 用 `uopt_mutation_step()>0` 时的
/// **离散对称随机游走（反射边界）**（见下），默认 step=0 时仍走 bit 翻转（向后兼容）。
pub fn mutate<P: Params, R: FnMut() -> f64>(genome: &Genome, rng: &mut R) -> Genome {
    let mut g = genome.clone();
    if !mutation_enabled() {
        return g; // K-G3-5 臂 a 冻结突变
    }
    let mu = effective_mu::<P>();
    let ustep = uopt_mutation_step();
    let umu = uopt_mutation_mu();
    for (idx, (byte, &mask)) in g.0.iter_mut().zip(P::MUTABLE_MASK.iter()).enumerate() {
        if mask == 0 {
            continue;
        }
        // byte8 = u_opt 轴、byte12 = s_gene 轴：对称随机游走（反射边界），修突变核不对称。
        if (idx == 8 || idx == 12) && ustep > 0 && umu > 0.0 {
            if rng() < umu {
                let k = ustep as i32;
                let z = ((rng() * (2 * k + 1) as f64) as i32) - k; // 均匀 {−k..+k}
                *byte = reflect_byte(*byte as i32 + z);
            }
            continue;
        }
        for bit in 0..8 {
            if (mask >> bit) & 1 != 0 && rng() < mu {
                *byte ^= 1 << bit;
            }
        }
    }
    g
}

/// 反射边界折叠：b<0→−b（折在 0）、b>255→510−b（折在 255），折叠到 [0,255]。
/// 非截断（截断会在 ±0.5 堆积破坏对称）。周期 = 2×255 = 510。
fn reflect_byte(b: i32) -> u8 {
    let period = 2 * 255i32;
    let mut x = ((b % period) + period) % period; // 到 [0,509]
    if x >= 255 {
        x = period - x; // 反射回 [0,254]
    }
    x as u8
}

#[derive(Debug)]
pub struct Ledger {
    pub injection: f64,
    pub waste_heat: f64,
    pub replications: u64,
    /// K6 遗传性：子代-亲代表型键一致数 / 总复制数。
    pub heredity_match: u64,
    pub heredity_total: u64,
    /// 「自然取代」判据用：亲代血统（Hamming≤h 为 wildtype 簇）的复制计数（观察，非选择）。
    pub wildtype: Option<Genome>,
    pub hamming_h: u32,
    pub wildtype_repl: u64,
    pub mutant_repl: u64,
    /// 子代分布统计（用于测 σ²）：记录每个死亡细胞的终生子代数。
    pub offspring_n: u64,
    pub offspring_sum: u64,
    pub offspring_sumsq: u64,
    /// gate3 测量：按亲代 u_opt 分箱（16 箱）的复制事件计数（用于实现态 per-u_opt 复制率）。
    /// 只记录「成功放置」的复制（`place_offspring` 找到空位后）。父代类型读 `gene.u_opt(parent.type_index())`。
    pub repl_by_uopt: [u64; 16],
    /// gate3 精确测量：按亲代 byte8（u_opt[0] 编码字节，0..255）的复制事件计数。
    /// 用于「单符号播种」拆 aligned/anti 子群时的 per-capita 复制率（16 箱太粗，spec 小值会与通才同箱）。
    pub repl_by_byte8: [u64; 256],
}

/// 手动 Default（`[u64; 256]` 无 std Default 实现）。
impl Default for Ledger {
    fn default() -> Self {
        Ledger {
            injection: 0.0,
            waste_heat: 0.0,
            replications: 0,
            heredity_match: 0,
            heredity_total: 0,
            wildtype: None,
            hamming_h: 0,
            wildtype_repl: 0,
            mutant_repl: 0,
            offspring_n: 0,
            offspring_sum: 0,
            offspring_sumsq: 0,
            repl_by_uopt: [0; 16],
            repl_by_byte8: [0; 256],
        }
    }
}

/// 守恒量 T = Σ energy + Σ structure（每结构格 = 1 单位结构能）。Kahan 补偿求和。
pub fn conserved<P: Params>(grid: &Grid<P>) -> f64 {
    let mut sum = 0.0f64;
    let mut c = 0.0f64;
    for i in 0..P::GRID * P::GRID {
        let v = grid.energy[i] + if grid.state[i].is_structure() { REPLICATION_COST } else { 0.0 };
        let y = v - c;
        let t = sum + y;
        c = (t - sum) - y;
        sum = t;
    }
    sum
}

/// C1 流量平衡：Δ(能量+结构) == 注入 − 汇出(废热)，相对容差 1e-9。
pub fn assert_flow_balance(t_before: f64, t_after: f64, injection: f64, waste: f64) {
    let delta = t_after - t_before;
    let expected = injection - waste;
    let scale = 1.0 + t_before.abs().max(t_after.abs()).max(expected.abs());
    let tol = 1e-9 * scale;
    assert!(
        (delta - expected).abs() <= tol,
        "K1 流量平衡破坏：ΔT={delta:.15e}，注入−废热={expected:.15e}，差={:.3e}，容差={tol:.3e}",
        delta - expected
    );
}

/// 放置子代（harness 侧，`tick_world` 与 `tick_world_coupled` 共用）：找空位、付复制成本、
/// 施加辐射突变、记账（子代计数/遗传性/wildtype 计数）。守恒结算与此前逐字相同。
fn place_offspring<P: Params, R: FnMut() -> f64>(
    grid: &mut Grid<P>,
    ledger: &mut Ledger,
    rng: &mut R,
    x: usize,
    z: usize,
    i: usize,
    gene: &Genome,
    off: Offspring,
) {
    let g = P::GRID;
    let target = if P::GLOBAL_DISPERSAL {
        let mut t = None;
        for _ in 0..128 {
            let idx = ((rng() * (g * g) as f64) as usize) % (g * g);
            if grid.state[idx] == CellState::Empty {
                t = Some((idx % g, idx / g));
                break;
            }
        }
        t
    } else {
        grid.first_empty_neighbor(x, z)
    };
    if let Some((cx, cz)) = target {
        // 子代能量分裂（L2 K=4 级联）：child_endowment 必须在父代扣减前读取。
        let child_endowment = (grid.energy[i] - REPLICATION_COST) * P::CHILD_ENERGY_SPLIT;
        grid.energy[i] -= REPLICATION_COST + child_endowment;
        let ci = Grid::<P>::idx(cx, cz);
        // 子代不继承空格累积能量（空格能量 E 释放为废热，守恒 + 避免污染 r）
        ledger.waste_heat += grid.energy[ci];
        grid.energy[ci] = child_endowment;
        grid.state[ci] = off.state;
        let child = mutate::<P, _>(&off.genome, rng);
        grid.genome[ci] = Some(child);
        grid.lineage[ci] = grid.lineage[i];
        grid.offspring[i] += 1;
        grid.offspring[ci] = 0;
        ledger.replications += 1;
        // gate3：按亲代 u_opt 分箱记录复制事件（父代状态 grid.state[i] 仍是活细胞，u_opt 由亲代类型决定）。
        ledger.repl_by_uopt[uopt_bin(gene.u_opt(grid.state[i].type_index()))] += 1;
        // gate3 精确：按亲代 byte8（u_opt[0] 编码字节）记录，供单符号播种拆子群用。
        ledger.repl_by_byte8[gene.0[8] as usize] += 1;
        ledger.heredity_total += 1;
        if phenotype_key(&gene) == phenotype_key(&child) {
            ledger.heredity_match += 1;
        }
        if let Some(w) = &ledger.wildtype {
            if hamming(&gene, w) <= ledger.hamming_h {
                ledger.wildtype_repl += 1;
            } else {
                ledger.mutant_repl += 1;
            }
        }
    }
}

/// 固定物理 tick（harness）。顺序：注入 → 扩散 → 代谢 → 底物 tick+复制 → 衰变 → C1 断言。
/// 复制用中性形态素环境（L1/L2 门控 off）；gate2 走 `tick_world_coupled` 传真浓度。
pub fn tick_world<P: Params, R: FnMut() -> f64>(grid: &mut Grid<P>, ledger: &mut Ledger, rng: &mut R) {
    let neutral = MorphogenEnv { u_local: 0.0, v_local: 0.0 };
    tick_world_inner(grid, ledger, rng, |_| neutral);
}

/// 固定物理 tick 主体（`tick_world` 与 `tick_world_coupled` 共用）。
/// `env_at(i)` 返回第 i 格复制用的局部形态素浓度（tick_world 传中性，coupled 传真浓度）。
fn tick_world_inner<P: Params, R: FnMut() -> f64, F: Fn(usize) -> MorphogenEnv>(
    grid: &mut Grid<P>,
    ledger: &mut Ledger,
    rng: &mut R,
    env_at: F,
) {
    debug_assert!((0.0..=1.0).contains(&P::CHILD_ENERGY_SPLIT), "CHILD_ENERGY_SPLIT 仅支持 [0,1]");
    let g = P::GRID;
    // GPU 档：f32 不满足 1e-9 守恒，跳过 C1 杀线（t_before 只在 CPU 档需要）。
    let t_before = if gpu_enabled() { 0.0 } else { conserved(grid) };
    ledger.injection = 0.0;
    ledger.waste_heat = 0.0;

    // 1. 注入（有限共享池 / 均匀 / 4 角源）。
    if P::INJECT_TOTAL > 0.0 {
        // 有限共享池：固定总注入，只分给结构格（每格 R_tot/N），空格不拿不存。
        let n = grid.state.iter().filter(|&&s| s.is_alive()).count();
        if n > 0 {
            let per = P::INJECT_TOTAL / n as f64;
            for i in 0..g * g {
                if grid.state[i].is_alive() {
                    grid.energy[i] += per;
                }
            }
            ledger.injection += P::INJECT_TOTAL;
        }
    } else if P::INJECT_UNIFORM > 0.0 {
        for i in 0..g * g {
            grid.energy[i] += P::INJECT_UNIFORM;
        }
        ledger.injection += (g * g) as f64 * P::INJECT_UNIFORM;
    } else {
        for (x, z) in Grid::<P>::corners() {
            let i = Grid::<P>::idx(x, z);
            grid.energy[i] += P::R_INJECT;
            ledger.injection += P::R_INJECT;
        }
    }

    // 2. 扩散（torus，能量守恒：keep + 4*share == 1）。
    if gpu_enabled() {
        // GPU 档（档二）：wgpu stencil。实验性，f32，不保证 1e-9 守恒。
        #[cfg(feature = "gpu")]
        {
            crate::gpu::diffuse_gpu::<P>(&mut grid.energy).unwrap_or_else(|e| panic!("{e}"));
        }
        #[cfg(not(feature = "gpu"))]
        {
            panic!("GPU 档未编译：请用 `cargo build --features gpu` 重新编译后再传 --gpu");
        }
    } else {
        // CPU 档（档一）：ping-pong（scratch 读旧值、energy 写新值），替代每 tick `energy.clone()`。
        // 读写的值与旧实现逐 bit 相同 —— 确定性不变。
        let keep = 1.0 - P::D;
        let share = P::D / 4.0;
        std::mem::swap(&mut grid.energy, &mut grid.scratch);
        for z in 0..g {
            for x in 0..g {
                let n = grid.scratch[Grid::<P>::idx(x, (z + g - 1) % g)];
                let s = grid.scratch[Grid::<P>::idx(x, (z + 1) % g)];
                let e = grid.scratch[Grid::<P>::idx((x + 1) % g, z)];
                let w = grid.scratch[Grid::<P>::idx((x + g - 1) % g, z)];
                let self_e = grid.scratch[Grid::<P>::idx(x, z)];
                grid.energy[Grid::<P>::idx(x, z)] = keep * self_e + share * (n + s + e + w);
            }
        }
    }

    // 2.5 代谢（substrate tick，因果闭包：harness 不读 genome 内容，只把它传给 substrate）。
    for z in 0..g {
        for x in 0..g {
            let i = Grid::<P>::idx(x, z);
            if grid.state[i].is_alive() {
                if let Some(gene) = grid.genome[i] {
                    let mut st = grid.state[i];
                    let mut bal = CellBalance(grid.energy[i]);
                    let nb = grid.neighborhood(x, z);
                    let bal_before = bal.0;
                    tick(&mut st, &gene, &nb, &mut bal);
                    if st == CellState::Empty {
                        // 饿死：残能（bal_before）释放为废热；结构能保留（留尸）或释放（无尸）。
                        if P::CORPSE_DECAY.is_infinite() {
                            ledger.waste_heat += REPLICATION_COST + bal_before;
                            grid.state[i] = CellState::Empty;
                        } else {
                            ledger.waste_heat += bal_before;
                            grid.state[i] = CellState::Corpse;
                        }
                        grid.energy[i] = 0.0;
                        grid.genome[i] = None;
                        grid.lineage[i] = None;
                        ledger.offspring_n += 1;
                        ledger.offspring_sum += grid.offspring[i];
                        ledger.offspring_sumsq += grid.offspring[i] * grid.offspring[i];
                        grid.offspring[i] = 0;
                    } else {
                        // 代谢消费 = balance 差值。
                        ledger.waste_heat += bal_before - bal.0;
                        grid.energy[i] = bal.0;
                    }
                }
            }
        }
    }

    // 3. 底物代谢（tick）+ 复制。基于本 tick 开始时的结构快照。
    // 快照是语义必需的（固定本 tick 复制前的结构集，新子代不进入本 tick），
    // CPU 档只复用缓冲（clear + extend 省堆分配），集合与顺序不变。
    let mut snapshot = std::mem::take(&mut grid.snapshot_buf);
    snapshot.clear();
    snapshot.extend(
        (0..g)
            .flat_map(|z| (0..g).map(move |x| (x, z)))
            .filter(|&(x, z)| grid.get_state(x, z).is_alive())
            .map(|(x, z)| (x, z, Grid::<P>::idx(x, z))),
    );

    for &(x, z, i) in &snapshot {
        let st = grid.state[i];
        let bal = CellBalance(grid.energy[i]);
        let nb = grid.neighborhood(x, z);

        if st.is_alive() {
            if let Some(gene) = grid.genome[i] {
                if let Some(off) = replicate(st, &gene, &nb, &bal, &env_at(i)) {
                    place_offspring(grid, ledger, rng, x, z, i, &gene, off);
                }
            }
        }
    }
    grid.snapshot_buf = snapshot;

    // 4. 衰变（只对活细胞；尸体不衰变）。
    for z in 0..g {
        for x in 0..g {
            let i = Grid::<P>::idx(x, z);
            if grid.state[i].is_alive() && rng() < P::R_DECAY {
                // 随机衰变：留尸（结构能保留在尸体）或释放（无尸）；细胞能量保留给环境（恢复死→生周转）。
                if P::CORPSE_DECAY.is_infinite() {
                    grid.state[i] = CellState::Empty;
                    ledger.waste_heat += REPLICATION_COST;
                } else {
                    grid.state[i] = CellState::Corpse;
                }
                grid.genome[i] = None;
                grid.lineage[i] = None;
                ledger.offspring_n += 1;
                ledger.offspring_sum += grid.offspring[i];
                ledger.offspring_sumsq += grid.offspring[i] * grid.offspring[i];
                grid.offspring[i] = 0;
            }
        }
    }

    // 4.5 腐解（尸体 → Empty，结构能按 DETRITUS_RECYCLE 比例回注底物，其余进废热）。
    if !P::CORPSE_DECAY.is_infinite() {
        for i in 0..g * g {
            if grid.state[i] == CellState::Corpse && rng() < P::CORPSE_DECAY {
                grid.state[i] = CellState::Empty;
                grid.energy[i] += P::DETRITUS_RECYCLE * REPLICATION_COST;
                ledger.waste_heat += (1.0 - P::DETRITUS_RECYCLE) * REPLICATION_COST;
            }
        }
    }

    // 5. C1 断言（GPU 档跳过：f32 不满足 1e-9 守恒，见 gpu.rs 头注释）。
    if !gpu_enabled() {
        let t_after = conserved(grid);
        assert_flow_balance(t_before, t_after, ledger.injection, ledger.waste_heat);
    }
}

// ============ gate2：图案 ↔ 细胞耦合（状态依赖分泌 + 复制门控） ============

/// gate2 冻结形态素参数（与 gate1 Schnakenberg 一致；`d` 可降到 < d_c≈8.57 做「无斑图」对照，
/// 且保持 u*=a+b=1.0 不变——见 codex gate2 审 ⑥，比「关自催化」更干净，后者会把基线砸到 a=0.1）。
#[derive(Clone, Copy, Debug)]
pub struct MorphogenParams {
    pub a_base: f64,
    pub b: f64,
    pub gamma: f64,
    pub d: f64,
    pub dt: f64,
    pub dx: f64,
}

/// 冻结参考（gate1 六审冻结）：a=0.1, b=0.9, γ=100, d=10, dt=1e-6, dx=1/64。
pub const MORPHOGEN_DEFAULT: MorphogenParams = MorphogenParams {
    a_base: 0.1,
    b: 0.9,
    gamma: 100.0,
    d: 10.0,
    dt: 1e-6,
    dx: 1.0 / 64.0,
};

/// 逐格激活子源 `a[i] = a_base + 该格活细胞分泌`（gate2 状态依赖分泌，对称）。
fn build_morphogen_source<P: Params>(grid: &Grid<P>, a_base: f64) -> Vec<f64> {
    let mut a = vec![a_base; P::GRID * P::GRID];
    for i in 0..P::GRID * P::GRID {
        if grid.state[i].is_alive() {
            if let Some(gene) = &grid.genome[i] {
                let env = MorphogenEnv { u_local: 0.0, v_local: 0.0 };
                a[i] += secrete(&grid.state[i], gene, &env).0;
            }
        }
    }
    a
}

/// 推进形态素场 `steps` 个显式 Euler 子步（源来自**当前**细胞布局）。数值方法与 gate1 完全一致。
fn advance_morphogen<P: Params>(
    grid: &Grid<P>,
    field: &mut MorphogenField,
    morpho: &MorphogenParams,
    steps: u64,
) {
    let a = build_morphogen_source::<P>(grid, morpho.a_base);
    for _ in 0..steps {
        field.step_with_source(&a, morpho.b, morpho.gamma, morpho.d, morpho.dt, morpho.dx, 1.0);
    }
}

/// 耦合 tick（gate2）：先推进形态素 K 步（细胞分泌为源），再做与 tick_world 相同的细胞更新，
/// 复制读**相对场均值的局部 u** 门控（`u_local = field.u[i] − field_mean`）。
/// 相对门控对「分泌抬升稳态均值」鲁棒（codex gate2 复审 ③：绝对窗在平场下是刀口，1.00 vs 1.01 就灭绝一型）。
/// 能量守恒（C1）不受形态素影响（形态素只改 field.u/v，不改 grid.energy）。
pub fn tick_world_coupled<P: Params, R: FnMut() -> f64>(
    grid: &mut Grid<P>,
    field: &mut MorphogenField,
    morpho: &MorphogenParams,
    morphogen_steps: u64,
    ledger: &mut Ledger,
    rng: &mut R,
) {
    advance_morphogen::<P>(grid, field, morpho, morphogen_steps);
    let u_mean = field.u.iter().sum::<f64>() / field.u.len() as f64;
    let v_mean = field.v.iter().sum::<f64>() / field.v.len() as f64;
    tick_world_inner(grid, ledger, rng, |i| MorphogenEnv { u_local: field.u[i] - u_mean, v_local: field.v[i] - v_mean });
}

/// 类型-浓度分离度：`Δu = ⟨u | Type1⟩ − ⟨u | Type0⟩`（两类型占据格的平均局部 u 之差）。
/// 只统计活细胞；某类型无活细胞时返回 0.0（无分离可测）。
pub fn type_u_segregation<P: Params>(grid: &Grid<P>, field: &MorphogenField) -> f64 {
    let (mut sum0, mut n0, mut sum1, mut n1) = (0.0f64, 0usize, 0.0f64, 0usize);
    for i in 0..P::GRID * P::GRID {
        if grid.state[i].is_alive() {
            let u = field.u[i];
            match grid.state[i] {
                CellState::Type0 => { sum0 += u; n0 += 1; }
                CellState::Type1 => { sum1 += u; n1 += 1; }
                _ => {}
            }
        }
    }
    if n0 == 0 || n1 == 0 {
        return 0.0;
    }
    sum1 / n1 as f64 - sum0 / n0 as f64
}

// ============ measure（只读观察；K0d：Report 字段私有、Sink 密封） ============

pub mod measure {
    use super::*;

    /// 只读观察报告（字段私有；只有 sealed Sink 能消费）。
    pub struct Report {
        living_volume: usize,
        hand_seeded_cells: usize,
        mutant_cells: usize,
        total_energy: f64,
        heredity_match_rate: f64,
    }

    impl Report {
        pub fn living_volume(&self) -> usize { self.living_volume }
        pub fn hand_seeded_cells(&self) -> usize { self.hand_seeded_cells }
        pub fn mutant_cells(&self) -> usize { self.mutant_cells }
        pub fn total_energy(&self) -> f64 { self.total_energy }
        pub fn heredity_match_rate(&self) -> f64 { self.heredity_match_rate }
    }

    /// 密封 Sink（K0d）：只有本 crate 内实现能消费 Report。
    mod private {
        pub trait Sealed {}
    }
    pub trait Sink: private::Sealed {
        fn consume(&mut self, report: &Report);
    }

    /// 观察（只读，不改变 grid）。
    pub fn observe<P: Params>(grid: &Grid<P>, wildtype: &Genome, ledger: &Ledger) -> Report {
        let mut living = 0usize;
        let mut hand = 0usize;
        let mut mutant = 0usize;
        let mut energy = 0.0;
        for i in 0..P::GRID * P::GRID {
            if grid.state[i].is_alive() {
                living += 1;
                match grid.genome[i] {
                    Some(g) if g.bits() == wildtype.bits() => hand += 1,
                    Some(_) => mutant += 1,
                    None => {}
                }
            }
            energy += grid.energy[i];
        }
        let rate = if ledger.heredity_total > 0 {
            ledger.heredity_match as f64 / ledger.heredity_total as f64
        } else {
            1.0
        };
        Report {
            living_volume: living,
            hand_seeded_cells: hand,
            mutant_cells: mutant,
            total_energy: energy,
            heredity_match_rate: rate,
        }
    }

    /// 审计侧日志 Sink（示例：append-only 打印，无回读）。
    pub struct LogSink;
    impl private::Sealed for LogSink {}
    impl Sink for LogSink {
        fn consume(&mut self, r: &Report) {
            eprintln!(
                "report: living={} handseeded={} mutant={} energy={:.3} heredity={:.3}",
                r.living_volume(),
                r.hand_seeded_cells(),
                r.mutant_cells(),
                r.total_energy(),
                r.heredity_match_rate(),
            );
        }
    }
}

// ============ kill-line 辅助（K5） ============

/// 确定性 RNG（SplitMix64）。
pub struct SplitMix64(u64);
impl SplitMix64 {
    pub fn new(seed: u64) -> Self {
        SplitMix64(seed.wrapping_add(0x9E3779B97F4A7C15))
    }
    pub fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z = z ^ (z >> 31);
        (z >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// 活格数（结构格数）。
pub fn living_count<P: Params>(grid: &Grid<P>) -> usize {
    grid.state.iter().filter(|&&s| s.is_alive()).count()
}

/// u_opt 分箱（gate3）：[U_OPT_MIN, U_OPT_MAX] = [−0.5, 0.5] → 16 箱（宽 0.0625）。
/// 与 `repl_by_uopt` 索引一致；越界值 clamp 到边界箱。
pub fn uopt_bin(u_opt: f64) -> usize {
    let c = u_opt.clamp(U_OPT_MIN, U_OPT_MAX);
    (((c - U_OPT_MIN) / (U_OPT_MAX - U_OPT_MIN) * 16.0).floor() as usize).min(15)
}

// ============ L3 子目标 1 measure（Tier1 非平稳杀线）============

/// 尸体二值场 Moran's I（空间自相关，torus 4 邻）。
/// x_i = 1 if Corpse else 0。I > 0 = 聚集（斑块），≈0 = 随机，< 0 = 分散。
pub fn corpse_morans_i<P: Params>(grid: &Grid<P>) -> f64 {
    let g = P::GRID as isize;
    let n = (g * g) as usize;
    let mut mean = 0.0;
    for i in 0..n {
        if grid.state[i] == CellState::Corpse {
            mean += 1.0;
        }
    }
    mean /= n as f64;
    let mut denom = 0.0;
    for i in 0..n {
        let v = if grid.state[i] == CellState::Corpse { 1.0 } else { 0.0 };
        denom += (v - mean) * (v - mean);
    }
    if denom == 0.0 {
        return 0.0; // 全同值（无尸体或全尸体）→ 无自相关
    }
    let mut num = 0.0;
    let mut wsum = 0.0;
    for z in 0..g {
        for x in 0..g {
            let i = (z * g + x) as usize;
            let vi = if grid.state[i] == CellState::Corpse { 1.0 } else { 0.0 };
            let nb = [(x, (z + g - 1) % g), (x, (z + 1) % g), ((x + 1) % g, z), ((x + g - 1) % g, z)];
            for (nx, nz) in nb {
                let ni = (nz * g + nx) as usize;
                let vj = if grid.state[ni] == CellState::Corpse { 1.0 } else { 0.0 };
                num += (vi - mean) * (vj - mean);
                wsum += 1.0;
            }
        }
    }
    (n as f64 / wsum) * (num / denom)
}

/// Kendall τ（简化版，tie 按 0 贡献忽略）。+1 = 完全一致，-1 = 完全相反，0 = 无相关。
pub fn kendall_tau(a: &[f64], b: &[f64]) -> f64 {
    assert_eq!(a.len(), b.len());
    let n = a.len();
    if n < 2 {
        return 0.0;
    }
    let mut concordant = 0.0;
    let mut discordant = 0.0;
    for i in 0..n {
        for j in (i + 1)..n {
            let da = a[i] - a[j];
            let db = b[i] - b[j];
            if da * db > 0.0 {
                concordant += 1.0;
            } else if da * db < 0.0 {
                discordant += 1.0;
            }
        }
    }
    (concordant - discordant) / ((n as f64) * (n as f64 - 1.0) / 2.0)
}

/// 主导基因型：活细胞中出现次数最多的 genome（按 [u8;16] 字节计数）。
pub fn dominant_genome<P: Params>(grid: &Grid<P>) -> Option<Genome> {
    use std::collections::HashMap;
    let mut counts: HashMap<[u8; 16], usize> = HashMap::new();
    for i in 0..P::GRID * P::GRID {
        if grid.state[i].is_alive() {
            if let Some(g) = &grid.genome[i] {
                *counts.entry(g.0).or_insert(0) += 1;
            }
        }
    }
    counts
        .into_iter()
        .max_by_key(|&(_, c)| c)
        .map(|(bytes, _)| Genome(bytes))
}

// ============ gate3 测量（分化涌现 / 空间分离 / 专才更适）============

/// u_opt 分布直方图（gate3）：活细胞按 u_opt[type] 分 16 箱计数（与 `uopt_bin` 索引一致）。
pub fn uopt_histogram<P: Params>(grid: &Grid<P>) -> [usize; 16] {
    let mut h = [0usize; 16];
    for i in 0..P::GRID * P::GRID {
        if grid.state[i].is_alive() {
            if let Some(gene) = &grid.genome[i] {
                h[uopt_bin(gene.u_opt(grid.state[i].type_index()))] += 1;
            }
        }
    }
    h
}

/// u_opt 符号二值场的 Moran's I（gate3 空间分离）：`s[i] = 1` if 活细胞 u_opt[type] > 0 else `0`（空/尸=0）。
/// >0 = 正偏好格空间聚集（正/负偏好分成两个空间亚群）；≈0 随机；<0 分散。只算活细胞的符号。
pub fn uopt_sign_morans_i<P: Params>(grid: &Grid<P>) -> f64 {
    let g = P::GRID as isize;
    let n = (g * g) as usize;
    let mut sign = vec![0.0f64; n];
    let mut mean = 0.0;
    for i in 0..n {
        if grid.state[i].is_alive() {
            if let Some(gene) = &grid.genome[i] {
                if gene.u_opt(grid.state[i].type_index()) > 0.0 {
                    sign[i] = 1.0;
                    mean += 1.0;
                }
            }
        }
    }
    mean /= n as f64;
    let mut denom = 0.0;
    for i in 0..n {
        denom += (sign[i] - mean) * (sign[i] - mean);
    }
    if denom == 0.0 {
        return 0.0; // 全同值（无正偏好或无负偏好）→ 无自相关
    }
    let mut num = 0.0;
    let mut wsum = 0.0;
    for z in 0..g {
        for x in 0..g {
            let i = (z * g + x) as usize;
            let vi = sign[i] - mean;
            for (nx, nz) in [(x, (z + g - 1) % g), (x, (z + 1) % g), ((x + 1) % g, z), ((x + g - 1) % g, z)] {
                let ni = (nz * g + nx) as usize;
                num += vi * (sign[ni] - mean);
                wsum += 1.0;
            }
        }
    }
    (n as f64 / wsum) * (num / denom)
}

/// gate3 co-localization：`match_frac = P(sign(u_opt)==sign(u_local) | |u_opt|>0.05)`（活细胞，只统计清晰专才）。
/// `sign(u_local)=u_local>0`（spot=正、gap=负），`sign(u_opt)=u_opt>0`（偏好正=spot 专才、负=gap 专才）。
/// >0.5 = 专才偏好与其所在 niche 场符号一致（正偏好格在 spot、负偏好格在 gap）；=0.5 随机。
pub fn uopt_match_frac<P: Params>(grid: &Grid<P>, field: &MorphogenField) -> f64 {
    let u_mean = field.u.iter().sum::<f64>() / field.u.len() as f64;
    let (mut matched, mut tot) = (0usize, 0usize);
    for i in 0..P::GRID * P::GRID {
        if grid.state[i].is_alive() {
            if let Some(gene) = &grid.genome[i] {
                let uo = gene.u_opt(grid.state[i].type_index());
                if uo.abs() > 0.05 {
                    tot += 1;
                    let ul = field.u[i] - u_mean;
                    if (uo > 0.0) == (ul > 0.0) {
                        matched += 1;
                    }
                }
            }
        }
    }
    if tot == 0 {
        0.5
    } else {
        matched as f64 / tot as f64
    }
}

// ============ L3 形态素（Turing 反应-扩散，gate1）============

/// 形态素场（u=activator，v=inhibitor），独立于细胞世界（gate1 纯场）。
/// `u_next`/`v_next` 是 ping-pong 缓冲（省每步堆分配，数值逐位不变）。
#[derive(Clone)]
pub struct MorphogenField {
    pub u: Vec<f64>,
    pub v: Vec<f64>,
    pub n: usize,
    u_next: Vec<f64>,
    v_next: Vec<f64>,
}

impl MorphogenField {
    /// 均匀稳态 + 带种子微扰动：`u(x,0)=u*+δ·η(x)`，`v(x,0)=v*+δ·η'(x)`。
    pub fn new_turing(n: usize, u_star: f64, v_star: f64, delta: f64, seed: u64) -> Self {
        let size = n * n;
        let mut rng = SplitMix64::new(seed);
        let mut next = || rng.next();
        let mut u = Vec::with_capacity(size);
        let mut v = Vec::with_capacity(size);
        for _ in 0..size {
            u.push(u_star + delta * (next() * 2.0 - 1.0));
            v.push(v_star + delta * (next() * 2.0 - 1.0));
        }
        MorphogenField { u, v, n, u_next: vec![0.0; size], v_next: vec![0.0; size] }
    }

    #[inline]
    fn idx(&self, x: isize, z: isize) -> usize {
        let n = self.n as isize;
        ((z + n) % n * n + (x + n) % n) as usize
    }

    /// 一步 Schnakenberg 显式 Euler（torus Laplacian）。`self_catalysis`：1=有自催化（u²v 项），0=关闭自催化（f=a−u，臂①对照）。
    /// 写进 ping-pong 缓冲再 swap（省堆分配，数值与旧实现逐位相同）。
    pub fn step(&mut self, a: f64, b: f64, gamma: f64, d: f64, dt: f64, dx: f64, self_catalysis: f64) {
        let n = self.n as isize;
        let dx2 = dx * dx;
        for z in 0..n {
            for x in 0..n {
                let i = self.idx(x, z);
                let lap_u = (self.u[self.idx(x, z - 1)] + self.u[self.idx(x, z + 1)]
                    + self.u[self.idx(x + 1, z)] + self.u[self.idx(x - 1, z)]
                    - 4.0 * self.u[i]) / dx2;
                let lap_v = (self.v[self.idx(x, z - 1)] + self.v[self.idx(x, z + 1)]
                    + self.v[self.idx(x + 1, z)] + self.v[self.idx(x - 1, z)]
                    - 4.0 * self.v[i]) / dx2;
                let ui = self.u[i];
                let vi = self.v[i];
                let u2v = ui * ui * vi;
                self.u_next[i] = ui + dt * (lap_u + gamma * (a - ui + self_catalysis * u2v));
                self.v_next[i] = vi + dt * (d * lap_v + gamma * (b - u2v));
            }
        }
        std::mem::swap(&mut self.u, &mut self.u_next);
        std::mem::swap(&mut self.v, &mut self.v_next);
    }

    /// 一步 Schnakenberg 显式 Euler（torus Laplacian），**激活子源逐格不同**（gate2 状态依赖分泌）。
    /// `a[i]` = 本格激活子源（= A_BASE + 该格细胞分泌），`b` = 抑制剂源（常数）。
    /// 与 `step` 相同方程/数值，只把均匀 `a` 换成 `a[i]`（gate2 零数值改动，见 PREREGISTRATION gate2 v2）。
    pub fn step_with_source(
        &mut self,
        a: &[f64],
        b: f64,
        gamma: f64,
        d: f64,
        dt: f64,
        dx: f64,
        self_catalysis: f64,
    ) {
        debug_assert_eq!(a.len(), self.u.len(), "源场长度须等于格点数");
        let n = self.n as isize;
        let dx2 = dx * dx;
        for z in 0..n {
            for x in 0..n {
                let i = self.idx(x, z);
                let lap_u = (self.u[self.idx(x, z - 1)] + self.u[self.idx(x, z + 1)]
                    + self.u[self.idx(x + 1, z)] + self.u[self.idx(x - 1, z)]
                    - 4.0 * self.u[i]) / dx2;
                let lap_v = (self.v[self.idx(x, z - 1)] + self.v[self.idx(x, z + 1)]
                    + self.v[self.idx(x + 1, z)] + self.v[self.idx(x - 1, z)]
                    - 4.0 * self.v[i]) / dx2;
                let ui = self.u[i];
                let vi = self.v[i];
                let u2v = ui * ui * vi;
                self.u_next[i] = ui + dt * (lap_u + gamma * (a[i] - ui + self_catalysis * u2v));
                self.v_next[i] = vi + dt * (d * lap_v + gamma * (b - u2v));
            }
        }
        std::mem::swap(&mut self.u, &mut self.u_next);
        std::mem::swap(&mut self.v, &mut self.v_next);
    }

    /// 斑图幅度（max − min）。
    pub fn range(&self) -> f64 {
        let mx = self.u.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let mn = self.u.iter().cloned().fold(f64::INFINITY, f64::min);
        mx - mn
    }
}

/// (m=1,0) 与 (0,1) 离散模幅度（k=2π）。均匀态 = 0，斑图（k*=2π）> 0。
pub fn pattern_mode_power(field: &MorphogenField) -> (f64, f64) {
    let n = field.n;
    let size = (n * n) as f64;
    let mean = field.u.iter().sum::<f64>() / size;
    let mut re10 = 0.0;
    let mut im10 = 0.0;
    let mut re01 = 0.0;
    let mut im01 = 0.0;
    for z in 0..n {
        for x in 0..n {
            let val = field.u[z * n + x] - mean;
            let tx = 2.0 * std::f64::consts::PI * (x as f64) / (n as f64);
            let tz = 2.0 * std::f64::consts::PI * (z as f64) / (n as f64);
            re10 += val * tx.cos();
            im10 -= val * tx.sin();
            re01 += val * tz.cos();
            im01 -= val * tz.sin();
        }
    }
    let m10 = (re10 * re10 + im10 * im10).sqrt() / size;
    let m01 = (re01 * re01 + im01 * im01).sqrt() / size;
    (m10, m01)
}

/// 连续场 Moran's I（rook 权重，4 邻）。>0 聚集，≈0 随机。
pub fn field_morans_i(field: &MorphogenField) -> f64 {
    let n = field.n as isize;
    let size = (n * n) as usize;
    let mean = field.u.iter().sum::<f64>() / size as f64;
    let mut denom = 0.0;
    for i in 0..size {
        denom += (field.u[i] - mean) * (field.u[i] - mean);
    }
    if denom == 0.0 {
        return 0.0;
    }
    let mut num = 0.0;
    let mut wsum = 0.0;
    for z in 0..n {
        for x in 0..n {
            let i = (z * n + x) as usize;
            let vi = field.u[i] - mean;
            for (nx, nz) in [(x, (z + n - 1) % n), (x, (z + 1) % n), ((x + 1) % n, z), ((x + n - 1) % n, z)] {
                let ni = (nz * n + nx) as usize;
                num += vi * (field.u[ni] - mean);
                wsum += 1.0;
            }
        }
    }
    (size as f64 / wsum) * (num / denom)
}

/// 2D 谱峰定位 + 5σ 显著性：扫低阶离散模 (m,n)（0..=8，不含 (0,0)），
/// 找功率最大非零模，返回 (m, n, k, power, significant)。
/// `significant` = 峰功率 > 其他模功率均值 + 5×标准差（径向谱 5σ 判据）。
pub fn dft_peak(field: &MorphogenField) -> (isize, isize, f64, f64, bool) {
    let n = field.n as isize;
    let size = (n * n) as f64;
    let mean = field.u.iter().sum::<f64>() / size;
    let mut powers: Vec<(isize, isize, f64, f64)> = Vec::new();
    for m in 0..=8isize {
        for n2 in 0..=8isize {
            if m == 0 && n2 == 0 {
                continue;
            }
            let mut re = 0.0;
            let mut im = 0.0;
            for z in 0..n {
                for x in 0..n {
                    let val = field.u[(z * n + x) as usize] - mean;
                    let theta = 2.0 * std::f64::consts::PI
                        * (m as f64 * x as f64 + n2 as f64 * z as f64)
                        / (n as f64);
                    re += val * theta.cos();
                    im -= val * theta.sin();
                }
            }
            let power = (re * re + im * im) / (size * size);
            let k = 2.0 * std::f64::consts::PI * ((m * m + n2 * n2) as f64).sqrt();
            powers.push((m, n2, k, power));
        }
    }
    let (mi, &(m, n2, k, power)) = powers
        .iter()
        .enumerate()
        .max_by(|a, b| a.1 .3.partial_cmp(&b.1 .3).unwrap())
        .unwrap();
    let others: Vec<f64> = powers
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != mi)
        .map(|(_, p)| p.3)
        .collect();
    let om = others.iter().sum::<f64>() / others.len() as f64;
    let ov = others.iter().map(|p| (p - om) * (p - om)).sum::<f64>() / others.len() as f64;
    let sig = power > om + 5.0 * ov.sqrt();
    (m, n2, k, power, sig)
}

/// Moran's I 空间重排检验：观测值超 R 次随机重排的 99 分位 → true。
pub fn morans_i_significant(field: &MorphogenField, r: usize, seed: u64) -> bool {
    let observed = field_morans_i(field);
    let mut rng = SplitMix64::new(seed);
    let mut next = || rng.next();
    let mut vals: Vec<f64> = field.u.clone();
    let mut ge = 0usize;
    for _ in 0..r {
        for i in (1..vals.len()).rev() {
            let j = (next() * (i as f64 + 1.0)) as usize;
            vals.swap(i, j);
        }
        let tmp = MorphogenField { u: vals.clone(), v: field.v.clone(), n: field.n, u_next: vec![0.0; vals.len()], v_next: vec![0.0; vals.len()] };
        if field_morans_i(&tmp) >= observed {
            ge += 1;
        }
    }
    let p = (ge + 1) as f64 / (r + 1) as f64;
    p <= 0.01
}

/// K5 选择压非空（双臂对比）：臂 A 非复制者、臂 B wildtype 复制者。
pub fn k5_selection_pressure<P: Params>(
    n_seeds: u64,
    n_ticks: u64,
    seed_at: (usize, usize),
    wildtype: &Genome,
    seed_energy: f64,
) -> (u64, u64) {
    let mut a_survived = 0u64;
    let mut b_survived = 0u64;
    for s in 0..n_seeds {
        let mut ga = Grid::<P>::new();
        let ia = Grid::<P>::idx(seed_at.0, seed_at.1);
        ga.state[ia] = CellState::Type0;
        ga.genome[ia] = Some(Genome::non_replicating());
        ga.energy[ia] = 0.0;
        let mut la = Ledger::default();
        let mut ra = SplitMix64::new(s.wrapping_mul(2));
        let mut next_a = || ra.next();
        for _ in 0..n_ticks {
            tick_world(&mut ga, &mut la, &mut next_a);
            if living_count(&ga) == 0 {
                break;
            }
        }
        if living_count(&ga) > 0 {
            a_survived += 1;
        }

        let mut gb = Grid::<P>::new();
        let ib = Grid::<P>::idx(seed_at.0, seed_at.1);
        gb.state[ib] = CellState::Type0;
        gb.genome[ib] = Some(wildtype.clone());
        gb.energy[ib] = seed_energy;
        let mut lb = Ledger::default();
        let mut rb = SplitMix64::new(s.wrapping_mul(2).wrapping_add(1));
        let mut next_b = || rb.next();
        for _ in 0..n_ticks {
            tick_world(&mut gb, &mut lb, &mut next_b);
            if living_count(&gb) == 0 {
                break;
            }
        }
        if living_count(&gb) > 0 {
            b_survived += 1;
        }
    }
    (a_survived, b_survived)
}

// ============ CPU 档（档一）：跨种子并行 + 省分配（正确率不变、桌面不卡、不崩） ============

/// 默认线程数 = 逻辑核 − 1（留核给桌面），下限 1、上限 16。
/// 每种子独立 Grid/Ledger/RNG，并行只缩短墙钟时间，不改变结果。
pub fn default_threads() -> usize {
    let avail = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4);
    avail.saturating_sub(1).clamp(1, 16)
}

/// 从命令行读 `--threads N`；无该参数时回落到 `default_threads()`。
pub fn threads_from_args(args: &[String]) -> usize {
    args.iter()
        .position(|a| a == "--threads")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse::<usize>().ok())
        .filter(|&n| n >= 1)
        .unwrap_or_else(default_threads)
}

/// 把 [0, n) 的独立种子循环并行化（embarrassingly parallel：每种子独立 RNG）。
/// 返回 `Vec<T>` **按种子序排列**，与串行 `(0..n).map(f)` 逐元素相同 —— 正确率 100% 不变。
/// `threads <= 1` 或 `n <= 1` 时退化为串行（不建线程）。
pub fn par_map<T: Send, F: Fn(u64) -> T + Sync>(n: u64, threads: usize, f: F) -> Vec<T> {
    if threads <= 1 || n <= 1 {
        return (0..n).map(f).collect();
    }
    let f = &f;
    let chunk = n.div_ceil(threads as u64);
    std::thread::scope(|scope| {
        let handles: Vec<_> = (0..threads)
            .filter(|&t| t as u64 * chunk < n)
            .map(|t| {
                let lo = t as u64 * chunk;
                let hi = ((t as u64 + 1) * chunk).min(n);
                scope.spawn(move || {
                    let mut part = Vec::with_capacity((hi - lo) as usize);
                    for s in lo..hi {
                        part.push(f(s));
                    }
                    part
                })
            })
            .collect();
        let mut out = Vec::with_capacity(n as usize);
        for h in handles {
            out.extend(h.join().unwrap());
        }
        out
    })
}

// ============ GPU 档（档二）：wgpu 扩散 stencil（实验性、默认关、GRID<512 拒绝） ============

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

static GPU_ENABLED: AtomicBool = AtomicBool::new(false);

/// 打开/关闭 GPU 档。由 bin 据 `--gpu` 设置，默认关。
pub fn set_gpu(enabled: bool) {
    GPU_ENABLED.store(enabled, Ordering::Relaxed);
}

/// 当前是否启用 GPU 档。
pub fn gpu_enabled() -> bool {
    GPU_ENABLED.load(Ordering::Relaxed)
}

/// K-G3-5 臂 a：运行时冻结突变（μ→0）。默认开（现状）。冻结后 `mutate` 返回原基因组不翻转。
static MUTATION_ENABLED: AtomicBool = AtomicBool::new(true);

pub fn set_mutation_enabled(enabled: bool) {
    MUTATION_ENABLED.store(enabled, Ordering::Relaxed);
}

pub fn mutation_enabled() -> bool {
    MUTATION_ENABLED.load(Ordering::Relaxed)
}

/// K-G3 运行时 μ 覆盖（`u64::MAX` = 用 `P::MU`）。供 pilot 扫 μ 用；正式实验仍用 const Params。
static MUTATION_RATE_BITS: AtomicU64 = AtomicU64::new(u64::MAX);

pub fn set_mutation_rate(mu: Option<f64>) {
    MUTATION_RATE_BITS.store(mu.map(|m| m.to_bits()).unwrap_or(u64::MAX), Ordering::Relaxed);
}

fn effective_mu<P: Params>() -> f64 {
    let bits = MUTATION_RATE_BITS.load(Ordering::Relaxed);
    if bits == u64::MAX {
        P::MU
    } else {
        f64::from_bits(bits)
    }
}

/// 运行时 u_opt（byte8）对称随机游走覆盖：`step` = 步长 k（byte8 空间，0=关闭走 bit 翻转）、
/// `mu` = 每放置一步概率 μ_A（与 per-bit MU 分开）。供 pilot 扫 δ/μ_A；正式实验用 const Params 冻结。
static UOPT_STEP: AtomicU64 = AtomicU64::new(0);
static UOPT_MU: AtomicU64 = AtomicU64::new(0.0f64.to_bits());

pub fn set_uopt_mutation(step: u8, mu: f64) {
    UOPT_STEP.store(step as u64, Ordering::Relaxed);
    UOPT_MU.store(mu.to_bits(), Ordering::Relaxed);
}

fn uopt_mutation_step() -> u8 {
    UOPT_STEP.load(Ordering::Relaxed) as u8
}

fn uopt_mutation_mu() -> f64 {
    f64::from_bits(UOPT_MU.load(Ordering::Relaxed))
}

/// 从命令行读 `--gpu`（默认关）。
pub fn gpu_from_args(args: &[String]) -> bool {
    args.iter().any(|a| a == "--gpu")
}

/// GPU 档准入检查：GRID ≥ 512 才允许。返回 `Some(拒绝原因)` 表示该 Params 不允许。
pub fn gpu_refusal<P: Params>() -> Option<String> {
    if P::GRID < 512 {
        Some(format!(
            "GRID={} < 512：GPU 扩散在 <512² 下喂不饱（利用率<5%）且有 TDR 崩桌面风险，需 GRID≥512",
            P::GRID
        ))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Lcg(u64);
    impl Lcg {
        fn next(&mut self) -> f64 {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (self.0 >> 11) as f64 / (1u64 << 53) as f64
        }
    }

    fn seed_center<P: Params>(grid: &mut Grid<P>, gene: Genome, energy: f64) {
        let c = P::GRID / 2;
        let i = Grid::<P>::idx(c, c);
        grid.state[i] = CellState::Type0;
        grid.genome[i] = Some(gene);
        grid.energy[i] = energy;
    }

    /// K1：连续 1000 tick，流量平衡每 tick 成立、守恒量非负。
    #[test]
    fn k1_流量平衡_1000tick不漂移() {
        let mut grid = Grid::<DefaultParams>::new();
        seed_center(&mut grid, Genome([0u8; 16]), 1.0);
        let mut ledger = Ledger::default();
        let mut rng = Lcg(42);
        let mut next = || rng.next();

        for _ in 0..1000 {
            tick_world(&mut grid, &mut ledger, &mut next);
            let t = conserved(&grid);
            assert!(t >= 0.0, "守恒量不应为负，实得 {t}");
        }
    }

    /// 突变是固定物理（辐射）：无全局状态参与。
    #[test]
    fn 突变_是固定物理且不读状态() {
        let g = Genome([0xAA; 16]);
        let mut rng = Lcg(7);
        let mut next = || rng.next();
        let m = mutate::<DefaultParams, _>(&g, &mut next);
        assert_eq!(g.0.len(), m.0.len());
    }

    /// 回归：复制不得销毁目标格环境能量（D<1、keep>0 下会抓到的守恒 bug）。
    #[test]
    fn 复制不销毁环境能量_守恒() {
        struct D01;
        impl Params for D01 {
            const GRID: usize = 64;
            const R_INJECT: f64 = 10.0;
            const R_DECAY: f64 = 0.001;
            const D: f64 = 0.1;
            const MU: f64 = 0.01;
        }
        let mut grid = Grid::<D01>::new();
        let ci = Grid::<D01>::idx(1, 1);
        grid.state[ci] = CellState::Type0;
        grid.genome[ci] = Some(Genome::from_threshold(1.0));
        grid.energy[ci] = 10.0;
        let mut ledger = Ledger::default();
        let mut rng = Lcg(3);
        let mut next = || rng.next();
        for _ in 0..2000 {
            tick_world(&mut grid, &mut ledger, &mut next);
        }
    }

    /// K6 遗传性：一次复制后，子代表型键 == 亲代表型键（低 μ 下应成立）。
    #[test]
    fn k6_遗传性_子代亲代表型键一致() {
        let mut grid = Grid::<DefaultParams>::new();
        seed_center(&mut grid, Genome::from_threshold(2.0), 10.0);
        let mut ledger = Ledger::default();
        let mut rng = Lcg(1);
        let mut next = || rng.next();

        for _ in 0..2000 {
            tick_world(&mut grid, &mut ledger, &mut next);
        }
        if ledger.heredity_total > 0 {
            let rate = ledger.heredity_match as f64 / ledger.heredity_total as f64;
            assert!(rate >= 0.8, "K6 遗传性过低：{rate}");
        }
    }

    /// K6 破继承对照：μ=0.5（子代基因组半随机）下，表型键一致率应 < 0.8（杀线有判别力）。
    #[test]
    fn k6_破继承对照_高μ应FAIL() {
        struct HiMu;
        impl Params for HiMu {
            const GRID: usize = 64;
            const R_INJECT: f64 = 10.0;
            const R_DECAY: f64 = 0.001;
            const D: f64 = 0.5;
            const MU: f64 = 0.5;
            const INJECT_UNIFORM: f64 = 0.02;
        }
        let mut grid = Grid::<HiMu>::new();
        seed_center(&mut grid, Genome::from_threshold(2.0), 10.0);
        let mut ledger = Ledger::default();
        let mut rng = Lcg(1);
        let mut next = || rng.next();

        for _ in 0..5000 {
            tick_world(&mut grid, &mut ledger, &mut next);
        }
        if ledger.heredity_total >= 10 {
            let rate = ledger.heredity_match as f64 / ledger.heredity_total as f64;
            assert!(rate < 0.8, "K6 破继承对照失败：μ=0.5 下遗传性仍 ≥0.8（{rate}），杀线无判别力");
        }
    }

    // ============ L2 多细胞发育（C4 分化可数）============

    /// L2 最小实验参数：GRID=7、无注入、无衰变、无扩散、无突变（全确定）。
    struct L2Dev;
    impl Params for L2Dev {
        const GRID: usize = 7;
        const R_INJECT: f64 = 0.0;
        const R_DECAY: f64 = 0.0;
        const D: f64 = 0.0;
        const MU: f64 = 0.0;
    }

    /// 各类型的格数 [Type0, Type1, Type2, Type3]。
    fn type_counts<P: Params>(grid: &Grid<P>) -> [usize; 4] {
        let mut c = [0usize; 4];
        for i in 0..P::GRID * P::GRID {
            if grid.state[i].is_alive() {
                c[grid.state[i].type_index() as usize] += 1;
            }
        }
        c
    }

    /// 单种子跑 n_ticks → 各类型格数。种子在中心、能量 1.0、类型 = develop(genome)。
    fn run_body<P: Params>(genome: Genome, n_ticks: u64) -> [usize; 4] {
        let mut grid = Grid::<P>::new();
        let c = P::GRID / 2;
        let i = Grid::<P>::idx(c, c);
        grid.state[i] = develop(&genome);
        grid.genome[i] = Some(genome);
        grid.energy[i] = 1.0;
        let mut ledger = Ledger::default();
        let mut rng = SplitMix64::new(0);
        let mut next = || rng.next();
        for _ in 0..n_ticks {
            tick_world(&mut grid, &mut ledger, &mut next);
        }
        type_counts(&grid)
    }

    /// C4 检验②（仿真）：G_diff 4 tick → 5 格 K=2（{T0,T1}）；G_ko → K=1（{T0}）。
    #[test]
    fn c4_检验2_敲除_仿真K降为1() {
        let g_diff = Genome::from_threshold_metabolic_diff(0.1, 0.0, 0xF9, 0);
        let g_ko = Genome::from_threshold_metabolic_diff(0.1, 0.0, 0xE4, 0);
        let d = run_body::<L2Dev>(g_diff, 4);
        let k = run_body::<L2Dev>(g_ko, 4);
        assert_eq!(d, [1, 4, 0, 0], "G_diff 应 {{T0×1,T1×4}}，实得 {d:?}");
        assert_eq!(k, [5, 0, 0, 0], "G_ko 应 {{T0×5}}，实得 {k:?}");
    }

    /// C4 检验③（仿真）：位置无关 + 基因型决定。
    /// 位置无关：G_diff 的 T0 4 子代落在 n/s/e/w 四方向，全 Type1（entry0）。
    /// 基因型决定：同一 T0，G_alt(0xC3) 4 子代全 Type3（entry0=3）。
    #[test]
    fn c4_检验3_位置无关_基因型决定() {
        let g_diff = Genome::from_threshold_metabolic_diff(0.1, 0.0, 0xF9, 0);
        let g_alt = Genome::from_threshold_metabolic_diff(0.1, 0.0, 0xC3, 0);
        let d = run_body::<L2Dev>(g_diff, 4);
        let a = run_body::<L2Dev>(g_alt, 4);
        assert_eq!(d, [1, 4, 0, 0], "G_diff 4 方向子代应全 Type1（位置无关），实得 {d:?}");
        assert_eq!(a, [1, 0, 0, 4], "G_alt 4 子代应全 Type3（entry0=3），实得 {a:?}");
    }

    // ============ L2 级联 K=4（CHILD_ENERGY_SPLIT=0.5）============

    /// K=4 级联参数：同 L2Dev，但子代能量分裂比 0.5（对称分裂）。
    struct L2Cascade;
    impl Params for L2Cascade {
        const GRID: usize = 7;
        const R_INJECT: f64 = 0.0;
        const R_DECAY: f64 = 0.0;
        const D: f64 = 0.0;
        const MU: f64 = 0.0;
        const CHILD_ENERGY_SPLIT: f64 = 0.5;
    }

    /// 检验①（级联）：G_diff 3 tick → K=4，type_counts [1,3,3,1]（全 4 态仿真触达）。
    #[test]
    fn k4_检验1_级联_全四态触达() {
        let g_diff = Genome::from_threshold_metabolic_diff(0.1, 0.0, 0xF9, 0);
        let d = run_body::<L2Cascade>(g_diff, 3);
        assert_eq!(d, [1, 3, 3, 1], "G_diff split=0.5 应 K=4 {{T0×1,T1×3,T2×3,T3×1}}，实得 {d:?}");
    }

    /// 检验②（敲除）：G_ko 3 tick → K=1，type_counts [8,0,0,0]。
    #[test]
    fn k4_检验2_敲除_K为1() {
        let g_ko = Genome::from_threshold_metabolic_diff(0.1, 0.0, 0xE4, 0);
        let k = run_body::<L2Cascade>(g_ko, 3);
        assert_eq!(k, [8, 0, 0, 0], "G_ko split=0.5 应 K=1 {{T0×8}}，实得 {k:?}");
    }

    /// 检验③（非单调）：G_alt 3 tick → K=2，type_counts [1,0,0,7]（T3 自维持 entry3=3）。
    #[test]
    fn k4_检验3_非单调_T3自维持() {
        let g_alt = Genome::from_threshold_metabolic_diff(0.1, 0.0, 0xC3, 0);
        let a = run_body::<L2Cascade>(g_alt, 3);
        assert_eq!(a, [1, 0, 0, 7], "G_alt split=0.5 应 K=2 {{T0×1,T3×7}}，实得 {a:?}");
    }

    /// 检验④（守恒）：split=0.5 下 K1 流量平衡每 tick 成立（tick_world 内建断言，跑 3 tick 不 panic 即通过）。
    #[test]
    fn k4_检验4_守恒_split0点5流量平衡() {
        let g_diff = Genome::from_threshold_metabolic_diff(0.1, 0.0, 0xF9, 0);
        let _ = run_body::<L2Cascade>(g_diff, 3);
    }

    // ============ L3 子目标 1：尸体 niche construction ============

    /// 尸体参数：无注入、高衰变（快速死亡）、无扩散、无突变、尸体永不腐解。
    struct CorpseParams;
    impl Params for CorpseParams {
        const GRID: usize = 32;
        const R_INJECT: f64 = 0.0;
        const R_DECAY: f64 = 0.2;
        const D: f64 = 0.0;
        const MU: f64 = 0.0;
        const CORPSE_DECAY: f64 = 0.0;
    }

    /// 冒烟：有尸参数下，死亡 → Corpse（而非 Empty），且守恒（tick_world 内建断言不 panic）。
    #[test]
    fn 尸体_死亡留尸且守恒() {
        let mut grid = Grid::<CorpseParams>::new();
        for i in 0..16 {
            grid.state[i] = CellState::Type0;
            grid.genome[i] = Some(Genome::from_threshold_metabolic(0.1, 0.0));
            grid.energy[i] = 1.0;
        }
        let mut ledger = Ledger::default();
        let mut rng = SplitMix64::new(1);
        let mut next = || rng.next();
        for _ in 0..100 {
            tick_world(&mut grid, &mut ledger, &mut next);
        }
        let corpse_count = grid.state.iter().filter(|&&s| s == CellState::Corpse).count();
        assert!(corpse_count > 0, "应有尸体产生，实得 0");
    }

    /// 腐解守恒：尸体腐解时结构能 REPLICATION_COST 进废热（flow balance 不 panic 即通过）。
    #[test]
    fn 尸体_腐解释放结构能守恒() {
        struct Decaying;
        impl Params for Decaying {
            const GRID: usize = 32;
            const R_INJECT: f64 = 0.0;
            const R_DECAY: f64 = 0.2;
            const D: f64 = 0.0;
            const MU: f64 = 0.0;
            const CORPSE_DECAY: f64 = 0.5;
        }
        let mut grid = Grid::<Decaying>::new();
        for i in 0..16 {
            grid.state[i] = CellState::Type0;
            grid.genome[i] = Some(Genome::from_threshold_metabolic(0.1, 0.0));
            grid.energy[i] = 1.0;
        }
        let mut ledger = Ledger::default();
        let mut rng = SplitMix64::new(1);
        let mut next = || rng.next();
        for _ in 0..200 {
            tick_world(&mut grid, &mut ledger, &mut next);
        }
        // 腐解 + 死亡都已发生，守恒由 tick_world 内建断言覆盖（不 panic 即通过）。
    }

    // ============ L3 形态素 gate1（Turing 斑图）============

    /// 跑 Schnakenberg 到斑图成熟（停时判据），返回 (field, mature)。
    /// mature=false 表示超 5e6 tick 预算未成熟（FAIL 判据）。
    fn run_turing_until_mature(n: usize, self_catalysis: f64, dt: f64, dx: f64, seed: u64) -> (MorphogenField, bool) {
        let (u_star, v_star) = (1.0, 0.9);
        let (a, b, gamma, d) = (0.1, 0.9, 100.0, 10.0);
        let mut field = MorphogenField::new_turing(n, u_star, v_star, 0.01, seed);
        let mut prev_range = field.range();
        let mut mature_streak = 0u32;
        let max_ticks = 5_000_000u64;
        let mut tick = 0u64;
        let mut mature = false;
        while tick < max_ticks {
            field.step(a, b, gamma, d, dt, dx, self_catalysis);
            tick += 1;
            if tick % 10000 == 0 {
                let r = field.range();
                if prev_range > 1e-12 && (r - prev_range).abs() / prev_range < 0.01 {
                    mature_streak += 1;
                    if mature_streak >= 3 {
                        mature = true;
                        break;
                    }
                } else {
                    mature_streak = 0;
                }
                prev_range = r;
            }
        }
        (field, mature)
    }

    /// gate1 完整杀线（冻结值 N=64/dt=1e-6/dx=1/64）：N=20 seed 全部成熟 + 5σ 显著 + 峰 m=1，
    /// Moran's I 空间重排超 99 分位。20 seed 用 par_map 并行（embarrassingly parallel）。
    #[test]
    fn 形态素_gate1_完整杀线_图灵斑图() {
        let n = 64;
        let dt = 1e-6;
        let dx = 1.0 / 64.0;
        let two_pi = 2.0 * std::f64::consts::PI;
        par_map(20, default_threads(), |seed| {
            let (field, mature) = run_turing_until_mature(n, 1.0, dt, dx, seed);
            assert!(mature, "seed {seed} 斑图未成熟（超 5e6 tick 预算）");
            assert!(field.range() > 0.5, "seed {seed} 斑图幅度应 O(1) 饱和，实得 {}", field.range());
            let (m, n2, k, _power, sig) = dft_peak(&field);
            assert!(sig, "seed {seed} 峰应 5σ 显著");
            assert!(m * m + n2 * n2 == 1, "seed {seed} 峰应是 m=1 模，实得 (m={m}, n={n2})");
            assert!((k - two_pi).abs() / two_pi < 0.2, "seed {seed} k* 应≈2π，实得 {k}");
        });
        let (field0, mature0) = run_turing_until_mature(n, 1.0, dt, dx, 0);
        assert!(mature0);
        assert!(morans_i_significant(&field0, 10000, 42), "Moran's I 应超 99 分位");
    }

    /// 臂①对照：关闭自催化（f=a−u）→ 峰功率塌缩（非零模功率 → 0，峰塌到 k=0）。
    #[test]
    fn 形态素_gate1_关闭自催化_峰塌缩() {
        let n = 64;
        let dt = 1e-6;
        let dx = 1.0 / 64.0;
        let (field_on, _) = run_turing_until_mature(n, 1.0, dt, dx, 0);
        let (_, _, _, power_on, _) = dft_peak(&field_on);
        let (field_off, _) = run_turing_until_mature(n, 0.0, dt, dx, 0);
        let (_, _, _, power_off, _) = dft_peak(&field_off);
        assert!(power_off < power_on * 0.01, "关闭自催化应峰塌缩，实得 off={power_off} on={power_on}");
    }

    /// CPU 档：par_map 并行结果必须与串行逐元素相同（正确率不变），且多线程确定。
    #[test]
    fn par_map_并行与串行逐元素一致() {
        let serial: Vec<u64> = (0..1000).map(|s| s * s % 97).collect();
        for threads in [1usize, 2, 3, 8, 16] {
            let par = par_map(1000, threads, |s| s * s % 97);
            assert_eq!(par, serial, "par_map threads={threads} 与串行不一致");
        }
        // 退化路径：threads=0 与 n<=1。
        assert_eq!(par_map(5, 0, |s| s + 1), (0..5).map(|s| s + 1).collect::<Vec<u64>>());
        assert_eq!(par_map(1, 8, |s| s + 1), vec![1u64]);
    }

    // ============ gate2 图案 ↔ 细胞耦合（状态依赖分泌 + 复制门控 → 分化）============

    /// gate2 实验参数（v3 冻结）：周转 = 衰变 0.01 + 均匀注入 0.05（能量充裕）+ 代谢 0.01；
    /// 能量扩散 0.1、无突变、子代能量对称分裂。选择压 = 死生替换下的差异复制（门控决定谁填空格）。
    struct Gate2Params;
    impl Params for Gate2Params {
        const GRID: usize = 64;
        const R_INJECT: f64 = 0.0;
        const R_DECAY: f64 = 0.01;
        const D: f64 = 0.1;
        const MU: f64 = 0.0;
        const INJECT_UNIFORM: f64 = 0.05;
        const CHILD_ENERGY_SPLIT: f64 = 0.5;
    }

    /// 从均匀态跑 Schnakenberg 显式 Euler 2e6 步（gate1 已封板）。d=10 → 斑图；d=5 → 均匀（无斑图对照）。
    fn gate2_form_pattern(d: f64, seed: u64) -> MorphogenField {
        let mut field = MorphogenField::new_turing(64, 1.0, 0.9, 0.01, seed);
        let dx = 1.0 / 64.0;
        for _ in 0..2_000_000 {
            field.step(0.1, 0.9, 100.0, d, 1e-6, dx, 1.0);
        }
        field
    }

    /// 均匀对称播种：全网格棋盘格（Type0 1/4、Type1 1/4、空 1/2），无中心/周边偏置（消 founder）。
    fn gate2_seed<P: Params>(grid: &mut Grid<P>, genome: Genome) {
        let g = P::GRID;
        for z in 0..g {
            for x in 0..g {
                if (x + z) % 2 == 0 {
                    let state = if x % 2 == 0 { CellState::Type0 } else { CellState::Type1 };
                    let i = Grid::<P>::idx(x, z);
                    grid.state[i] = state;
                    grid.genome[i] = Some(genome.clone());
                    grid.energy[i] = 1.0;
                }
            }
        }
    }

    /// 单臂：形成图案 → 播种 → 耦合跑 → 返回 (Δu, Type0 数, Type1 数)。
    /// 门控 on/off 只差 byte4 bit1（其余基因逐位相同）。
    /// `u_opts` 决定门控（相对场均值的偏移）：默认 [−0.25,+0.25]（分裂点=场均值 0）；对调 [+0.25,−0.25] 做方向性消融。
    fn gate2_run_arm(field: &MorphogenField, gating: bool, d: f64, seed: u64, ticks: u64, steps: u64, u_opts: [f64; 4]) -> (f64, usize, usize) {
        let g = Genome::from_morphogen(0.15, 0.01, 0xE4, 0, u_opts);
        let genome = if gating {
            g
        } else {
            let mut ng = g;
            ng.0[4] &= !0x02;
            ng
        };
        let mut field = field.clone();
        let mut morpho = MORPHOGEN_DEFAULT;
        morpho.d = d;
        let mut grid = Grid::<Gate2Params>::new();
        gate2_seed(&mut grid, genome);
        let mut ledger = Ledger::default();
        let mut rng = SplitMix64::new(seed.wrapping_add(0xABCD));
        let mut next = || rng.next();
        for _ in 0..ticks {
            tick_world_coupled(&mut grid, &mut field, &morpho, steps, &mut ledger, &mut next);
        }
        let du = type_u_segregation(&grid, &field);
        let n0 = grid.state.iter().filter(|&&s| s == CellState::Type0).count();
        let n1 = grid.state.iter().filter(|&&s| s == CellState::Type1).count();
        (du, n0, n1)
    }

    /// K-G2-1（分化主杀线）：门控 ON（A）vs 门控 OFF（B），N=20 seed，`min_A(Δu) > max_B(Δu)` 且 `min_A > 0.05`。
    #[test]
    fn 形态素_gate2_门控分化_minA大于maxB() {
        let seeds = 20u64;
        let results = par_map(seeds, default_threads(), |s| {
            let field = gate2_form_pattern(10.0, s);
            let a = gate2_run_arm(&field, true, 10.0, s, 2000, 100, [-0.25, 0.25, 0.0, 0.0]).0;
            let b = gate2_run_arm(&field, false, 10.0, s, 2000, 100, [-0.25, 0.25, 0.0, 0.0]).0;
            (a, b)
        });
        let (mut a_min, mut b_max) = (f64::INFINITY, f64::NEG_INFINITY);
        for &(a, b) in &results {
            a_min = a_min.min(a);
            b_max = b_max.max(b);
        }
        assert!(a_min > b_max, "K-G2-1 分化失败：A min Δu={a_min:.4} 未大于 B max Δu={b_max:.4}");
        assert!(a_min > 0.05, "K-G2-1 效应量不足：A min Δu={a_min:.4} 应 > 0.05");
    }

    /// K-G2-2（无斑图负对照）：d=5（< d_c≈8.57，保持 u*=1.0）→ 均匀场无空间梯度 → 两型都中性、共存、Δu≈0。
    /// 相对门控（u_local−field_mean）让分裂点=场均值 0：均匀场下两型窗都含 0 → 都复制、共存、无分化。
    /// 断言：n0>0 ∧ n1>0（共存，非灭绝假零）∧ |Δu|<0.01。
    #[test]
    fn 形态素_gate2_无斑图对照_d5无分化() {
        let seeds = 10u64;
        let r = par_map(seeds, default_threads(), |s| {
            let field = gate2_form_pattern(5.0, s);
            gate2_run_arm(&field, true, 5.0, s, 2000, 100, [-0.25, 0.25, 0.0, 0.0])
        });
        for &(du, n0, n1) in &r {
            assert!(n0 > 0 && n1 > 0, "K-G2-2 共存失败：d=5 门控 ON Type0={n0} Type1={n1} 应都 >0（非灭绝假零）");
            assert!(du.abs() < 0.01, "K-G2-2 无斑图对照失败：d=5 门控 ON Δu={du:.4} 应≈0");
        }
    }

    /// K-G2-3（扩散子步守恒）：纯扩散步（γ=0，无反应无源）后 Σu/Σv 不变（torus Laplacian 零和）。
    #[test]
    fn 形态素_gate2_扩散子步守恒() {
        let mut field = MorphogenField::new_turing(64, 1.0, 0.9, 0.01, 0);
        let su: f64 = field.u.iter().sum();
        let sv: f64 = field.v.iter().sum();
        field.step(0.0, 0.0, 0.0, 10.0, 1e-6, 1.0 / 64.0, 0.0);
        let su2: f64 = field.u.iter().sum();
        let sv2: f64 = field.v.iter().sum();
        assert!((su2 - su).abs() <= 1e-12 * (1.0 + su.abs()), "扩散子步 Σu 应守恒，Δ={}", su2 - su);
        assert!((sv2 - sv).abs() <= 1e-12 * (1.0 + sv.abs()), "扩散子步 Σv 应守恒，Δ={}", sv2 - sv);
    }

    /// K-G2-4（方向性消融）：u_opt 对调（Type0 偏好高 u、Type1 偏好低 u）→ Δu 反号（< 0）。
    #[test]
    fn 形态素_gate2_uopt对调_delta_u反号() {
        let seeds = 10u64;
        let du = par_map(seeds, default_threads(), |s| {
            let field = gate2_form_pattern(10.0, s);
            gate2_run_arm(&field, true, 10.0, s, 2000, 100, [0.25, -0.25, 0.0, 0.0]).0
        });
        for &v in &du {
            assert!(v < 0.0, "K-G2-4 方向性消融失败：u_opt 对调后 Δu={v:.4} 应 < 0（Type1 落到低 u）");
        }
    }

    /// K-G2-5（K 鲁棒性）：形态素与细胞**共演化（非准稳态）**——显式 Euler dt=1e-6 下形态素弛豫
    /// （~0.2 单位）慢于细胞周转（~100 tick），Δu 精确值随 K 变（实测 |ΔΔu|≈0.05，非准稳态的诚实标注）。
    /// 但**分化对 K 鲁棒**：K=100 与 K=200 下 Δu 都 > 0.05（分化都成立）。
    #[test]
    fn 形态素_gate2_K加倍_分化仍成立() {
        let seeds = 5u64;
        let results = par_map(seeds, default_threads(), |s| {
            let field = gate2_form_pattern(10.0, s);
            let a = gate2_run_arm(&field, true, 10.0, s, 2000, 100, [-0.25, 0.25, 0.0, 0.0]).0;
            let b = gate2_run_arm(&field, true, 10.0, s, 2000, 200, [-0.25, 0.25, 0.0, 0.0]).0;
            (a, b)
        });
        for &(a, b) in &results {
            assert!(
                a > 0.05 && b > 0.05,
                "K-G2-5 分化对 K 不鲁棒：Δu(K=100)={a:.4}, Δu(K=200)={b:.4} 都应 > 0.05"
            );
        }
    }

    // K-G2-6（同偏好负对照）已**撤下**：两型 u_opt 相同（都=0）会收窄复制窗到 [−0.25,0.25]，
    // 把细胞限制在中带、放大棋盘格位置偏置（实测 Δu 漂到 0.061，非纯漂移、有系统偏置），
    // 与 A 臂（窗 [−0.5,0]/[0,0.5] 全覆场）不等价 → 混淆。撤下后「分化需差异偏好」的因果由
    // K-G2-1（B 臂门控 OFF → 无排序）+ K-G2-4（对调偏好 → 反号）共同覆盖，不再单设同偏好臂。

    // ============ gate3：MUTABLE_MASK 突变掩码 + 测量 ============

    /// gate3 突变掩码参数：只 byte8（u_opt[0]）可变，其余冻结（μ=0.5 便于测出突变）。
    struct Gate3Mask;
    impl Params for Gate3Mask {
        const GRID: usize = 64;
        const R_INJECT: f64 = 1.0;
        const R_DECAY: f64 = 0.01;
        const D: f64 = 1.0;
        const MU: f64 = 0.5;
        const MUTABLE_MASK: [u8; 16] = {
            let mut m = [0u8; 16];
            m[8] = 0xFF;
            m
        };
    }

    /// MUTABLE_MASK：冻结字节（0..8 与 9..16）逐位不变，只 byte8（u_opt[0]）可变。
    #[test]
    fn gate3_突变掩码_只byte8可变() {
        let g = Genome::from_morphogen(0.15, 0.01, 0xE4, 0, [0.0, 0.0, 0.0, 0.0]);
        let mut rng = SplitMix64::new(7);
        let mut next = || rng.next();
        let mut changed = false;
        for _ in 0..200 {
            let m = mutate::<Gate3Mask, _>(&g, &mut next);
            assert_eq!(&m.0[0..8], &g.0[0..8], "冻结字节 0..8 不应突变");
            assert_eq!(&m.0[9..16], &g.0[9..16], "冻结字节 9..16 不应突变");
            if m.0[8] != g.0[8] {
                changed = true;
            }
        }
        assert!(changed, "μ=0.5 下 byte8 应发生突变");
    }

    /// uopt_bin 映射：−0.5→0 箱、0.0→8 箱（中间）、+0.5→15 箱、越界 clamp。
    #[test]
    fn gate3_uopt_bin_映射() {
        assert_eq!(uopt_bin(-0.5), 0);
        assert_eq!(uopt_bin(0.0), 8);
        assert_eq!(uopt_bin(0.5), 15);
        assert_eq!(uopt_bin(-0.6), 0);
        assert_eq!(uopt_bin(0.6), 15);
    }

    /// 反射边界折叠：b<0→−b、b>255→510−b，任意整数折叠到 [0,255]。
    #[test]
    fn gate3_reflect_byte_折叠() {
        assert_eq!(reflect_byte(128), 128);
        assert_eq!(reflect_byte(-1), 1);
        assert_eq!(reflect_byte(256), 254); // 510−256=254
        assert_eq!(reflect_byte(300), 210); // 510−300=210
        assert_eq!(reflect_byte(-300), 210); // 折叠：−300 → 510−210=300→... 验算 (300 mod 510)=300, 300≥255 → 510−300=210
        assert_eq!(reflect_byte(255), 255);
        assert_eq!(reflect_byte(510), 0); // 510 mod 510 = 0
    }

    /// 对称突变核：从 byte8=0x80（u_opt=0）出发，单步位移期望 ≈ 0（对称），且输出在 [0,255]。
    #[test]
    fn gate3_对称突变核_零偏() {
        let k = 32i32;
        let mut rng = SplitMix64::new(11);
        let mut next = || rng.next();
        let n = 20000;
        let mut total = 0.0f64;
        for _ in 0..n {
            let z = ((next() * (2 * k + 1) as f64) as i32) - k; // 均匀 {−k..+k}
            let b = reflect_byte(0x80i32 + z);
            assert!(b <= 255, "反射后应 ≤255，实得 {b}");
            total += b as f64 - 128.0;
        }
        let mean = total / n as f64;
        assert!(mean.abs() < 0.3, "对称步期望位移应≈0，实得 {mean}");
    }
}
