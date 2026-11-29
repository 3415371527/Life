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

/// 辐射突变（μ/位）：每 bit 以 μ 概率翻转。固定物理过程，属 harness。
pub fn mutate<P: Params, R: FnMut() -> f64>(genome: &Genome, rng: &mut R) -> Genome {
    let mut g = genome.clone();
    for byte in g.0.iter_mut() {
        for bit in 0..8 {
            if rng() < P::MU {
                *byte ^= 1 << bit;
            }
        }
    }
    g
}

#[derive(Debug, Default)]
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
}

/// 守恒量 T = Σ energy + Σ structure（每结构格 = 1 单位结构能）。Kahan 补偿求和。
pub fn conserved<P: Params>(grid: &Grid<P>) -> f64 {
    let mut sum = 0.0f64;
    let mut c = 0.0f64;
    for i in 0..P::GRID * P::GRID {
        let v = grid.energy[i] + if grid.state[i] == CellState::Structure { REPLICATION_COST } else { 0.0 };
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

/// 固定物理 tick（harness）。顺序：注入 → 扩散 → 代谢 → 底物 tick+复制 → 衰变 → C1 断言。
pub fn tick_world<P: Params, R: FnMut() -> f64>(grid: &mut Grid<P>, ledger: &mut Ledger, rng: &mut R) {
    let g = P::GRID;
    // GPU 档：f32 不满足 1e-9 守恒，跳过 C1 杀线（t_before 只在 CPU 档需要）。
    let t_before = if gpu_enabled() { 0.0 } else { conserved(grid) };
    ledger.injection = 0.0;
    ledger.waste_heat = 0.0;

    // 1. 注入（有限共享池 / 均匀 / 4 角源）。
    if P::INJECT_TOTAL > 0.0 {
        // 有限共享池：固定总注入，只分给结构格（每格 R_tot/N），空格不拿不存。
        let n = grid.state.iter().filter(|&&s| s == CellState::Structure).count();
        if n > 0 {
            let per = P::INJECT_TOTAL / n as f64;
            for i in 0..g * g {
                if grid.state[i] == CellState::Structure {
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
            if grid.state[i] == CellState::Structure {
                if let Some(gene) = grid.genome[i] {
                    let mut st = grid.state[i];
                    let mut bal = CellBalance(grid.energy[i]);
                    let nb = grid.neighborhood(x, z);
                    let bal_before = bal.0;
                    tick(&mut st, &gene, &nb, &mut bal);
                    if st == CellState::Empty {
                        // 饿死：结构能 1.0 + 残能（bal_before）释放为废热。
                        ledger.waste_heat += REPLICATION_COST + bal_before;
                        grid.state[i] = CellState::Empty;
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
            .filter(|&(x, z)| grid.get_state(x, z) == CellState::Structure)
            .map(|(x, z)| (x, z, Grid::<P>::idx(x, z))),
    );

    for &(x, z, i) in &snapshot {
        let st = grid.state[i];
        let bal = CellBalance(grid.energy[i]);
        let nb = grid.neighborhood(x, z);

        if st == CellState::Structure {
            if let Some(gene) = grid.genome[i] {
                if let Some(off) = replicate(&gene, &nb, &bal) {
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
                        grid.energy[i] -= REPLICATION_COST;
                        let ci = Grid::<P>::idx(cx, cz);
                        // 子代不继承空格累积能量（空格能量 E 释放为废热，守恒 + 避免污染 r）
                        ledger.waste_heat += grid.energy[ci];
                        grid.energy[ci] = 0.0;
                        grid.state[ci] = CellState::Structure;
                        let child = mutate::<P, _>(&off.genome, rng);
                        grid.genome[ci] = Some(child);
                        grid.lineage[ci] = grid.lineage[i];
                        grid.offspring[i] += 1;
                        grid.offspring[ci] = 0;
                        ledger.replications += 1;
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
            }
        }
    }
    grid.snapshot_buf = snapshot;

    // 4. 衰变。
    for z in 0..g {
        for x in 0..g {
            let i = Grid::<P>::idx(x, z);
            if grid.state[i] == CellState::Structure && rng() < P::R_DECAY {
                let waste = REPLICATION_COST + grid.energy[i];
                grid.state[i] = CellState::Empty;
                grid.energy[i] = 0.0;
                grid.genome[i] = None;
                grid.lineage[i] = None;
                ledger.offspring_n += 1;
                ledger.offspring_sum += grid.offspring[i];
                ledger.offspring_sumsq += grid.offspring[i] * grid.offspring[i];
                grid.offspring[i] = 0;
                ledger.waste_heat += waste;
            }
        }
    }

    // 5. C1 断言（GPU 档跳过：f32 不满足 1e-9 守恒，见 gpu.rs 头注释）。
    if !gpu_enabled() {
        let t_after = conserved(grid);
        assert_flow_balance(t_before, t_after, ledger.injection, ledger.waste_heat);
    }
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
            if grid.state[i] == CellState::Structure {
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
    grid.state.iter().filter(|&&s| s == CellState::Structure).count()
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
        ga.state[ia] = CellState::Structure;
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
        gb.state[ib] = CellState::Structure;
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

use std::sync::atomic::{AtomicBool, Ordering};

static GPU_ENABLED: AtomicBool = AtomicBool::new(false);

/// 打开/关闭 GPU 档。由 bin 据 `--gpu` 设置，默认关。
pub fn set_gpu(enabled: bool) {
    GPU_ENABLED.store(enabled, Ordering::Relaxed);
}

/// 当前是否启用 GPU 档。
pub fn gpu_enabled() -> bool {
    GPU_ENABLED.load(Ordering::Relaxed)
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
        grid.state[i] = CellState::Structure;
        grid.genome[i] = Some(gene);
        grid.energy[i] = energy;
    }

    /// K1：连续 1000 tick，流量平衡每 tick 成立、守恒量非负。
    #[test]
    fn k1_流量平衡_1000tick不漂移() {
        let mut grid = Grid::<DefaultParams>::new();
        seed_center(&mut grid, Genome([0u8; 8]), 1.0);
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
        let g = Genome([0xAA; 8]);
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
        grid.state[ci] = CellState::Structure;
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
}
