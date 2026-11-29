//! 受控入侵/固定实验（PREREGISTRATION-INVASION-FIXATION.md）。
//!
//! 测固定概率 P_fix(Δs)：已知 fitness 优势 Δs 的入侵者，1 格低频入侵已饱和 resident，能否固定。
//! fitness = 输入变量（threshold），μ=0（无突变），血统按祖先 lineage 追踪（中性对照也能区分）。
//! 用法：cargo run --release --bin cellflesh_invasion

use life::cellflesh::*;

/// 冻结参数（PREREGISTRATION-INVASION-FIXATION §3）。
#[allow(non_camel_case_types)]
pub struct PInv;
impl Params for PInv {
    const GRID: usize = 64;
    const R_INJECT: f64 = 10.0;
    const R_DECAY: f64 = 0.001;
    const D: f64 = 0.5; // keep=0.5：保留能量，让单细胞能从种子能量桥接到建群
    const MU: f64 = 0.0; // 竞争阶段无突变
    const INJECT_TOTAL: f64 = 40.0; // 有限共享池：固定总注入，只分给结构格（R* 承载量 = 40/m）
}

/// 全局扩散消融（量化局部竞争 → N_e 缩小）：子代投放进任意空格（全局混合）。
#[allow(non_camel_case_types)]
pub struct PInvGlobal;
impl Params for PInvGlobal {
    const GRID: usize = 64;
    const R_INJECT: f64 = 10.0;
    const R_DECAY: f64 = 0.001;
    const D: f64 = 0.5;
    const MU: f64 = 0.0;
    const INJECT_TOTAL: f64 = 40.0;
    const GLOBAL_DISPERSAL: bool = true;
}

const SEED_ENERGY: f64 = 500.0; // 大种子能量：让 resident 可靠建群（Allee 效应桥接）
const ESTABLISH_N: usize = 10; // 建立阈值：入侵谱系达到 ≥10 格即「建立」（P_est，K-I3 口径）
const T_SAT: u64 = 5000;
const T_COMP: u64 = 15000;
const N_SEEDS: u64 = 300;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Outcome {
    Fixated,      // invader lineage 占满全群、resident lineage 灭绝
    Extinct,      // invader lineage 灭绝（resident 存活）
    Coexist,      // 两者都存活
    NoEstablish,  // resident 在饱和相就灭绝（实验无效，单独计）
}

/// 单次入侵：饱和 resident → 放 1 格 invader → 竞争 → 结局。
fn run_invasion<P: Params>(
    resident: Genome,
    invader: Genome,
    n_sat: u64,
    n_comp: u64,
    seed: u64,
) -> (Outcome, usize) {
    let mut grid = Grid::<P>::new();
    let mut ledger = Ledger::default();
    let mut rng = SplitMix64::new(seed);
    let mut next = || rng.next();

    // 饱和相：1 格 resident（lineage 0）于近源 (1,1)。
    let si = Grid::<P>::idx(1, 1);
    grid.state[si] = CellState::Type0;
    grid.genome[si] = Some(resident);
    grid.lineage[si] = Some(0);
    grid.energy[si] = SEED_ENERGY;
    for _ in 0..n_sat {
        tick_world(&mut grid, &mut ledger, &mut next);
        if living_count(&grid) == 0 {
            return (Outcome::NoEstablish, 0); // resident 未建群（实验无效）
        }
    }

    // 入侵相：随机选一个 resident 细胞改成 invader（继承其能量与位置，无 founder 优势）。
    // 这是「突变产生」的自然引入方式，不是 500 能量的 founder 入场（codex 三审 ①⑤ 的 confound）。
    let resident_cells: Vec<usize> = (0..P::GRID * P::GRID)
        .filter(|&i| grid.state[i].is_structure() && grid.lineage[i] == Some(0))
        .collect();
    if resident_cells.is_empty() {
        return (Outcome::NoEstablish, 0);
    }
    let pick = ((next() * resident_cells.len() as f64) as usize) % resident_cells.len();
    let ii = resident_cells[pick];
    grid.genome[ii] = Some(invader);
    grid.lineage[ii] = Some(1); // 能量与位置不变（公平的突变引入）

    let mut max_inv = 1usize;
    for _ in 0..n_comp {
        tick_world(&mut grid, &mut ledger, &mut next);
        // 早停：入侵者谱系灭绝 或 固定（resident 谱系灭绝）即吸收，省算力（中性臂大多早期灭绝）。
        let mut inv_count = 0usize;
        let mut res_alive = false;
        for i in 0..P::GRID * P::GRID {
            if grid.state[i].is_structure() {
                match grid.lineage[i] {
                    Some(1) => inv_count += 1,
                    Some(0) => res_alive = true,
                    _ => {}
                }
            }
        }
        max_inv = max_inv.max(inv_count);
        if inv_count == 0 || !res_alive {
            break;
        }
    }

    let (mut res, mut inv) = (0usize, 0usize);
    for i in 0..P::GRID * P::GRID {
        if grid.state[i].is_structure() {
            match grid.lineage[i] {
                Some(0) => res += 1,
                Some(1) => inv += 1,
                _ => {}
            }
        }
    }
    let outcome = if inv > 0 && res == 0 {
        Outcome::Fixated
    } else if inv == 0 {
        Outcome::Extinct
    } else {
        Outcome::Coexist
    };
    (outcome, max_inv)
}

/// 固定概率：返回 (fixated, extinct, coexist, no_establish, established)。
/// P_fix = fixated / (fixated + extinct + coexist)，排除 NoEstablish（实验无效）。
/// P_est = established / (valid)，established = 谱系达到 ≥ ESTABLISH_N 格的种子数（建立概率，K-I3 用）。
/// CPU 档：跨种子并行（par_map），每种子独立 RNG，结果与串行逐 bit 相同。
fn p_fix<P: Params>(resident: Genome, invader: Genome, n_seeds: u64, n_sat: u64, n_comp: u64, threads: usize) -> (u64, u64, u64, u64, u64) {
    let outcomes = par_map(n_seeds, threads, |s| run_invasion::<P>(resident, invader, n_sat, n_comp, s));
    let (mut fix, mut ext, mut co, mut ne, mut est) = (0u64, 0u64, 0u64, 0u64, 0u64);
    for (o, max_inv) in outcomes {
        match o {
            Outcome::Fixated => fix += 1,
            Outcome::Extinct => ext += 1,
            Outcome::Coexist => co += 1,
            Outcome::NoEstablish => ne += 1,
        }
        if o != Outcome::NoEstablish && max_inv >= ESTABLISH_N {
            est += 1;
        }
    }
    (fix, ext, co, ne, est)
}

/// 测单类型平衡种群大小 N（饱和后平均活格数，多种子平均），用于漂变基线 1/N 与 fitness∝1/T 验证。
/// CPU 档：跨种子并行（par_map），每种子独立 RNG，结果与串行逐 bit 相同。
fn measure_n<P: Params>(genome: Genome, n_sat: u64, n_meas: u64, n_seeds: u64, threads: usize) -> f64 {
    let totals = par_map(n_seeds, threads, |seed| {
        let mut grid = Grid::<P>::new();
        let si = Grid::<P>::idx(1, 1);
        grid.state[si] = CellState::Type0;
        grid.genome[si] = Some(genome);
        grid.lineage[si] = Some(0);
        grid.energy[si] = SEED_ENERGY;
        let mut ledger = Ledger::default();
        let mut rng = SplitMix64::new(seed);
        let mut next = || rng.next();
        for _ in 0..n_sat {
            tick_world(&mut grid, &mut ledger, &mut next);
        }
        let mut total = 0u64;
        for _ in 0..n_meas {
            tick_world(&mut grid, &mut ledger, &mut next);
            total += living_count(&grid) as u64;
        }
        total
    });
    let sum: u64 = totals.iter().sum();
    sum as f64 / (n_seeds * n_meas) as f64
}

/// 测低密度指数增长期的 per-capita 复制率 r(T)（fitness 的实测值，非构造恒等式）。
/// 从 1 格种子跑，只在低密度（N≤500，未饱和）期累计 replications/cell-tick。
fn measure_growth_rate<P: Params>(genome: Genome, n_ticks: u64, seed: u64) -> f64 {
    let mut grid = Grid::<P>::new();
    let si = Grid::<P>::idx(1, 1);
    grid.state[si] = CellState::Type0;
    grid.genome[si] = Some(genome);
    grid.lineage[si] = Some(0);
    grid.energy[si] = SEED_ENERGY;
    let mut ledger = Ledger::default();
    let mut rng = SplitMix64::new(seed);
    let mut next = || rng.next();
    let mut cell_ticks = 0u64;
    for _ in 0..n_ticks {
        tick_world(&mut grid, &mut ledger, &mut next);
        let n = living_count(&grid);
        cell_ticks += n as u64;
        if n == 0 || n > 500 {
            break; // 灭绝或接近饱和，退出低密度期
        }
    }
    ledger.replications as f64 / cell_ticks.max(1) as f64
}

/// 测平衡相的子代分布方差 σ²（每个细胞终生子代数），返回 (mean, σ², 记录细胞数)。
fn measure_offspring_variance<P: Params>(genome: Genome, n_sat: u64, n_meas: u64, seed: u64) -> (f64, f64, u64) {
    let mut grid = Grid::<P>::new();
    let si = Grid::<P>::idx(1, 1);
    grid.state[si] = CellState::Type0;
    grid.genome[si] = Some(genome);
    grid.lineage[si] = Some(0);
    grid.energy[si] = SEED_ENERGY;
    let mut ledger = Ledger::default();
    let mut rng = SplitMix64::new(seed);
    let mut next = || rng.next();
    for _ in 0..n_sat {
        tick_world(&mut grid, &mut ledger, &mut next);
    }
    let (n0, sum0, sq0) = (ledger.offspring_n, ledger.offspring_sum, ledger.offspring_sumsq);
    for _ in 0..n_meas {
        tick_world(&mut grid, &mut ledger, &mut next);
    }
    let n = ledger.offspring_n - n0;
    let sum = ledger.offspring_sum - sum0;
    let sq = ledger.offspring_sumsq - sq0;
    let mean = sum as f64 / n.max(1) as f64;
    let var = (sq as f64 / n.max(1) as f64) - mean * mean;
    (mean, var, n)
}

/// Wilson 95% 置信区间。
fn wilson_ci(k: u64, n: u64) -> (f64, f64) {
    if n == 0 {
        return (0.0, 0.0);
    }
    let z = 1.96;
    let p = k as f64 / n as f64;
    let denom = 1.0 + z * z / n as f64;
    let center = (p + z * z / (2.0 * n as f64)) / denom;
    let half = z * (p * (1.0 - p) / n as f64 + z * z / (4.0 * n as f64 * n as f64)).sqrt() / denom;
    (center - half, center + half)
}

/// 双比例 z 检验（两臂 fix 比例 vs 中性），返回 (z, 双尾 p 值近似)。
fn two_prop_z(fix1: u64, n1: u64, fix2: u64, n2: u64) -> (f64, f64) {
    let p1 = fix1 as f64 / n1 as f64;
    let p2 = fix2 as f64 / n2 as f64;
    let ppool = (fix1 + fix2) as f64 / (n1 + n2) as f64;
    let se = (ppool * (1.0 - ppool) * (1.0 / n1 as f64 + 1.0 / n2 as f64)).sqrt().max(1e-12);
    let z = (p1 - p2) / se;
    // 双尾 p（正态近似，erf 用 Abramowitz–Stegun）。
    let t = 1.0 / (1.0 + 0.3275911 * z.abs());
    let erf = 1.0 - (((((1.061405429 * t - 1.453152027) * t) + 1.421413741) * t - 0.284496736) * t + 0.254829592) * t * (-(z.abs() * z.abs())).exp();
    let p = 1.0 - erf;
    (z, p)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let threads = threads_from_args(&args);
    println!("# CPU 档（档一）：跨种子并行，线程数 = {threads}（可用 `--threads N` 覆盖）");

    let gpu = gpu_from_args(&args);
    if gpu {
        if let Some(msg) = gpu_refusal::<PInv>() {
            eprintln!("GPU 档（档二）拒绝：{msg}");
            std::process::exit(1);
        }
        eprintln!("# GPU 档（档二）已开：实验性（f32 不守恒、结果与 CPU 不逐 bit 相同），仅用于大规模网格性能探索");
    }
    set_gpu(gpu);

    // L1 独立 fitness 轴 = 代谢率（byte5），非复制阈值。阈值固定 0.2（尺度统一后），只变代谢率。
    let m_resident = 0.30;
    let resident = Genome::from_threshold_metabolic(0.2, m_resident);
    // 每臂独立 n_seeds 和 T_comp：中性臂多跑（3000）压窄 CI；mid 臂拉长 T_comp（50000）消除截断。
    let arms = [
        ("neutral m=0.30", Genome::from_threshold_metabolic(0.2, 0.30), 3000u64, 1000000u64), // T_comp=100万 tick（=13.4万事件，超固定时间~8.65万事件）
        ("mid     m=0.15", Genome::from_threshold_metabolic(0.2, 0.15), 300u64, 50000u64),
        ("fit     m=0.05", Genome::from_threshold_metabolic(0.2, 0.05), 300u64, 100000u64), // 拉长消截断
    ];

    // fitness 验证：N(m) 应 ∝ 1/m（代谢率基的 R*），r(m) 低密度增长率。
    println!("# fitness 验证（代谢率轴：N(m) ∝ 1/m）：");
    let types = [
        ("m=0.30", Genome::from_threshold_metabolic(0.2, 0.30)),
        ("m=0.15", Genome::from_threshold_metabolic(0.2, 0.15)),
        ("m=0.05", Genome::from_threshold_metabolic(0.2, 0.05)),
    ];
    let mut r_per_m = Vec::new();
    let mut n_per_m = Vec::new();
    for (mname, g) in types {
        let r = measure_growth_rate::<PInv>(g, 2000, 0);
        let n = measure_n::<PInv>(g, T_SAT, 10000, 10, threads);
        println!("  {mname}: r≈{r:.5}, N≈{n:.0}, N·m={:.1}（应≈ INJECT_TOTAL=40）", n * g.metabolic_rate());
        r_per_m.push(r);
        n_per_m.push(n);
    }
    println!("  r(m) 单调性: r(0.30)={:.4} r(0.15)={:.4} r(0.05)={:.4}（低代谢应更快增长）", r_per_m[0], r_per_m[1], r_per_m[2]);

    let n_res = n_per_m[0];
    // 子代方差 σ²（N_e 交叉验证的独立量）。
    let (offspring_mean, offspring_var, _n_dead) = measure_offspring_variance::<PInv>(resident, T_SAT, 10000, 0);
    let n_e_from_var = n_res / offspring_var.max(1e-9);
    println!("  子代分布: mean={offspring_mean:.3}, σ²={offspring_var:.3}, N/σ²={n_e_from_var:.0}");

    println!("# 入侵/固定实验：resident m={m_resident}（阈值固定 0.2）, N≈{n_res:.0}, T_sat={T_SAT}");

    let mut rows = Vec::new();
    for (label, inv, n_seeds, t_comp) in arms {
        let mi = inv.metabolic_rate();
        let s = (m_resident - mi) / m_resident; // 代谢率基选择系数
        let (fix, ext, co, ne, est) = p_fix::<PInv>(resident, inv, n_seeds, T_SAT, t_comp, threads);
        let valid = fix + ext + co;
        let pf_low = fix as f64 / valid as f64;
        let pf_high = (fix + co) as f64 / valid as f64;
        let pest = est as f64 / valid as f64; // 建立概率（K-I3 口径）
        let (ci_lo, ci_hi) = wilson_ci(fix, valid);
        rows.push((label.to_string(), s, fix, ext, co, ne, valid, pf_low, pf_high, ci_lo, ci_hi, pest));
        println!(
            "{label} | seeds={n_seeds} tcomp={t_comp} | s={s:+.3} | fix={fix} ext={ext} co={co} noest={ne} | P_fix={pf_low:.4}（区间[{pf_low:.4},{pf_high:.4}]，95%CI[{ci_lo:.4},{ci_hi:.4}]）P_est={pest:.4}"
        );
    }

    // 中性臂 = rows[0]，fit 臂 = rows[2]，mid 臂 = rows[1]。
    let (_, _, _, _, _, _, _, p0_low, _, ci0_lo, ci0_hi, p0_est) = rows[0];
    let (_, _, fix_fit, _, _, _, valid_fit, pfit_low, _, _, _, pfit_est) = rows[2];
    let (_, _, fix_mid, _, _, _, valid_mid, pmid_low, _, _, _, pmid_est) = rows[1];
    let (_, _, fix0, _, _, _, valid0, _, _, _, _, _) = rows[0];

    let (z_fit, p_fit_test) = two_prop_z(fix_fit, valid_fit, fix0, valid0);
    let (z_mid, p_mid_test) = two_prop_z(fix_mid, valid_mid, fix0, valid0);

    println!("\n# kill-line 判定");
    // K-I1 中性漂变基线：P_fix(0) ≈ 1/N（中性鞅，与空间结构无关）。
    let one_over_n = 1.0 / n_res.max(1.0);
    println!("K-I1 中性漂变基线: P_fix(0)={p0_low:.4} vs 1/N={one_over_n:.4}（CI[{ci0_lo:.4},{ci0_hi:.4}]）");
    // K-I2：有益臂 vs 中性 双比例 z 检验显著（p<0.05）且 P_fix 下界 ≥ 0.2。
    let k2_ok = p_fit_test < 0.05 && pfit_low >= 0.2;
    println!("K-I2 选择放大: fit vs neutral z={z_fit:.2} p={p_fit_test:.2e}（<0.05）且 P_fix下界={pfit_low:.3}≥0.2 → {}", if k2_ok { "PASS" } else { "FAIL" });
    // K-I3：剂量响应改用「建立概率 P_est」（低频段单调，不被固定率天花板饱和）。
    let k3_ok = p0_est <= pmid_est && pmid_est <= pfit_est;
    println!("K-I3 剂量响应(P_est): {p0_est:.4} ≤ {pmid_est:.4} ≤ {pfit_est:.4} → {}", if k3_ok { "PASS" } else { "FAIL" });
    println!("\n# 显著性（双比例 z，vs 中性）: mid z={z_mid:.2} p={p_mid_test:.2e}; fit z={z_fit:.2} p={p_fit_test:.2e}");
    println!("# 选择放大倍数: mid {:.0}×、fit {:.0}×（vs 中性 {p0_low:.4}）", pmid_low / p0_low.max(1e-9), pfit_low / p0_low.max(1e-9));

    // ④ 空间粘滞量化：全局扩散（任意空格）消融下的中性 P_fix(0) vs 局部扩散（邻格）。
    println!("\n# 空间粘滞量化（全局扩散消融）");
    let (gfix, gext, gco, gne, _gest) = p_fix::<PInvGlobal>(resident, resident, 3000, T_SAT, 15000, threads);
    let gvalid = gfix + gext + gco;
    let gp0 = if gvalid > 0 { gfix as f64 / gvalid as f64 } else { 0.0 };
    println!("全局扩散（任意空格）中性: P_fix(0)={gp0:.4}（fix={gfix}/{gvalid}, noest={gne}）");
    println!("局部扩散（邻格）中性:   P_fix(0)={p0_low:.4}（fix={fix0}/{valid0}）");
    let viscosity = p0_low / gp0.max(1e-9);
    println!("空间粘滞因子 = P_fix(局部)/P_fix(全局) = {viscosity:.2}×（>1 = 局部竞争放大中性固定）");
}
